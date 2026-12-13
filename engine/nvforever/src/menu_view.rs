//! The main menu draws no 3D (issue #4918).
//!
//! The game opens as a new game in Doc Mitchell's house with the main menu over it
//! (`nvf_play::main_menu`), held as under the pause menu. The menu's slideshow covers the
//! whole window, but the world camera went on drawing the house behind it every frame:
//! its depth prepass, sun shadow cascades, post-processing and the rest [observed: player
//! report R-5NDGPRFB, an RX 6700 XT at 73 % on the menu alone; changing Quality there
//! allocated the directional shadow maps, about 470 MiB in one second].
//!
//! While the menu is open, every active 3D camera is switched off and a 2D camera of the
//! window's draws the interface alone ([`MenuUiCamera`], the default UI camera then, since
//! the interface is otherwise drawn through the player's camera). From the frame after the menu closes the
//! 2D camera goes and the cameras switched off here are switched on again; a camera another
//! system switched on meanwhile (the water's reflection) is switched off again each frame,
//! so the menu holds them all [design]. Cameras that were already off (the Pip-Boy's, the
//! terminal's) are left as they are.
//!
//! Legacy GL also holds the view from the New Game request through the opaque intro
//! (not scripted films), including the frame before the intro consumes the request.
//! `NVF_LEGACY_INTRO_3D=1` restores the old intro path for A/B tests.
//! Log: `main menu: 3D view off`, `intro: 3D view off`, `main menu: 3D view on again`.

use bevy::prelude::*;
use bevy::ui::IsDefaultUiCamera;
use bevy::render::renderer::RenderAdapterInfo;

/// The 2D camera that draws the interface while the main menu is open.
#[derive(Component)]
pub struct MenuUiCamera;

/// A 3D camera switched off by the main menu, to be switched on when it closes.
#[derive(Component)]
pub struct MenuHeld;

/// Whether the main menu holds the 3D view now: while it is open.
pub fn holds_view(menu: Option<&nvf_play::main_menu::MainMenu>) -> bool {
    menu.is_some_and(|m| m.open)
}

/// Legacy GL only: the New Game film has an opaque fullscreen UI root.
// Scripted films keep their original path; they can be requested during play.
fn intro_cover(gl: bool, pending_or_playing: bool, scripted: bool, keep_3d: bool) -> bool {
    gl && pending_or_playing && !scripted && !keep_3d
}

fn holds_covered_view(
    menu: Option<&nvf_play::main_menu::MainMenu>,
    intro: Option<&nvf_play::intro::Intro>,
    adapter: Option<&RenderAdapterInfo>,
) -> bool {
    holds_view(menu) || intro.is_some_and(|film| {
        intro_cover(
            adapter.is_some_and(|a| a.backend == wgpu::Backend::Gl),
            film.is_playing() || film.new_game_pending(),
            film.playing_script_film(),
            std::env::var("NVF_LEGACY_INTRO_3D").is_ok_and(|v| v == "1"),
        )
    })
}

/// The 3D cameras of the window (not the menu's interface camera).
type WorldCameras<'w, 's> = Query<'w, 's, (Entity, &'static mut Camera, Has<MenuHeld>), (With<Camera3d>, Without<MenuUiCamera>)>;
/// The 3D cameras the menu switched off.
type HeldCameras<'w, 's> = Query<'w, 's, (Entity, &'static mut Camera), (With<MenuHeld>, Without<MenuUiCamera>)>;

/// While the menu is open: the interface camera, and every active 3D camera off.
fn hold(
    mut commands: Commands,
    menu: Option<Res<nvf_play::main_menu::MainMenu>>,
    intro: Option<Res<nvf_play::intro::Intro>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    mut cameras: WorldCameras,
    ui: Query<(), With<MenuUiCamera>>,
) {
    if !holds_covered_view(menu.as_deref(), intro.as_deref(), adapter.as_deref()) {
        return;
    }
    if ui.is_empty() {
        // Above every other camera of the window, clearing to black under the menu.
        commands.spawn((Camera2d, Camera { order: 1000, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() }, IsDefaultUiCamera, MenuUiCamera, Name::new("Main menu interface camera")));
    }
    let mut n = 0;
    for (e, mut cam, held) in &mut cameras {
        if cam.is_active {
            cam.is_active = false;
            if !held {
                commands.entity(e).insert(MenuHeld);
                n += 1;
            }
        }
    }
    if n > 0 {
        if holds_view(menu.as_deref()) {
            info!("main menu: 3D view off ({n} cameras)");
        } else {
            info!("intro: 3D view off ({n} cameras)");
        }
    }
}

/// Once the menu has closed: the held cameras on again and the interface camera gone. In
/// `First`, so the frame's PostUpdate works out the cameras' views (the sun's shadow
/// cascades among them) before they are drawn: switched on after it, bevy_pbr found no
/// cascades for the view and stopped [observed: smoke script-runner-menu, 2026-11-28].
fn release(
    mut commands: Commands,
    menu: Option<Res<nvf_play::main_menu::MainMenu>>,
    intro: Option<Res<nvf_play::intro::Intro>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    mut cameras: HeldCameras,
    ui: Query<Entity, With<MenuUiCamera>>,
) {
    if holds_covered_view(menu.as_deref(), intro.as_deref(), adapter.as_deref()) || ui.is_empty() {
        return;
    }
    for e in &ui {
        commands.entity(e).despawn();
    }
    let mut n = 0;
    for (e, mut cam) in &mut cameras {
        cam.is_active = true;
        commands.entity(e).remove::<MenuHeld>();
        n += 1;
    }
    info!("main menu: 3D view on again ({n} cameras)"); // also covers the legacy intro release
    if let Some(film) = intro.as_deref().filter(|film| film.handoff_trace_frames() > 0) {
        info!("PLAY-002 camera release: First, handoff_frames_remaining={}, restored={n}", film.handoff_trace_frames());
    }
}

/// PLAY-002: keep an independent opaque UI layer behind the BIK and across the
/// film-root removal. The real world camera is restored normally, so its grade
/// and pipelines can become ready. This is not a permanent hidden-world render.
#[derive(Component)]
struct OpeningCoverNode;

#[derive(Default)]
struct OpeningCover {
    entity: Option<Entity>,
    finished: bool,
    handoff_started: Option<f64>,
    grade_frame: Option<u32>,
}

// Safety exit only for missing/modified opening scripts or unavailable pipelines.
// The normal release is driven by actual opening grade + fresh render evidence.
const OPENING_COVER_CAP: f64 = 8.0;

fn opening_cover(
    mut commands: Commands,
    intro: Option<Res<nvf_play::intro::Intro>>,
    new_game: Option<Res<nvf_play::script::NewGame>>,
    script: Option<Res<nvf_play::script::ScriptState>>,
    mods: Option<Res<crate::imagespace::ScreenModifiers>>,
    gate: Option<Res<crate::pipeline_gate::PipelineGate>>,
    real: Option<Res<Time<Real>>>,
    camera: Query<(&Camera, &crate::imagespace::ImageSpaceGrade), With<nvf_play::PlayerCamera>>,
    mut colors: Query<&mut BackgroundColor, With<OpeningCoverNode>>,
    mut state: Local<OpeningCover>,
) {
    if state.finished || bevy::pbr::nvf_renderer() != bevy::pbr::NvfRenderer::Legacy { return; }
    let Some(intro) = intro else { return };
    let film = intro.new_game_pending() || (intro.is_playing() && !intro.playing_script_film());
    if state.entity.is_none() {
        if new_game.is_none() || !film { return; }
        // The film is z250. Build the cover before the film ends, not in Last
        // after UI layout. The default UI camera changes with menu_view::release.
        state.entity = Some(commands.spawn((
            OpeningCoverNode,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            BackgroundColor(Color::WHITE),
            GlobalZIndex(249),
            bevy::picking::Pickable::IGNORE,
            Name::new("Legacy opening handoff cover"),
        )).id());
    }
    if film { return; }
    let now = real.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
    let start = *state.handoff_started.get_or_insert(now);
    let stopped = new_game.is_none() || script.as_deref().is_some_and(|s| {
        s.off.is_some() || s.rt.as_ref().is_some_and(|rt| rt.restored_from_save)
    });
    let actual_grade = mods.as_deref().is_some_and(crate::imagespace::ScreenModifiers::opening_modifier_active);
    let active_camera = camera.single().ok().filter(|(cam, _)| cam.is_active);
    if actual_grade {
        if let Some((_, grade)) = active_camera {
            // While the script is fully opaque, match its colour. Never composite
            // a second partial fade over ImageSpace's own partial fade.
            if grade.fade.w >= 0.999 {
                if let Some(e) = state.entity {
                    if let Ok(mut color) = colors.get_mut(e) {
                        color.0 = Color::srgb(grade.fade.x.clamp(0.0, 1.0), grade.fade.y.clamp(0.0, 1.0), grade.fade.z.clamp(0.0, 1.0));
                    }
                }
            }
            if state.grade_frame.is_none() {
                state.grade_frame = Some(gate.as_deref().map_or(0, |g| g.frames()));
            }
        }
    }
    let ready = state.grade_frame.is_some_and(|first| gate.as_deref().is_none_or(|g| g.frames() != first && g.busy() == 0));
    // The global gate is only a conservative readiness proxy, not a present fence.
    // Do not strand an alternate start or hold the entire opening indefinitely.
    if ready || stopped || now - start >= OPENING_COVER_CAP {
        if let Some(e) = state.entity.take() { commands.entity(e).despawn(); }
        state.finished = true;
    }
}

pub struct MenuViewPlugin;

impl Plugin for MenuViewPlugin {
    fn build(&self, app: &mut App) {
        // Held in Last: after every system of the frame that switches a camera on (the
        // reflection's in PostUpdate), before the frame is drawn.
        app.add_systems(First, release).add_systems(Last, hold)
            .add_systems(Update, opening_cover.after(nvf_play::PlaySet::Ui).after(crate::imagespace::update_grade));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(open: bool) -> App {
        let mut app = App::new();
        let mut menu = nvf_play::main_menu::MainMenu::default();
        menu.open = open;
        app.insert_resource(menu).add_plugins(MenuViewPlugin);
        app
    }

    #[test]
    fn the_open_menu_switches_the_3d_view_off_and_back_on() {
        let mut app = app(true);
        let world_cam = app.world_mut().spawn((Camera3d::default(), Camera::default())).id();
        let off_cam = app.world_mut().spawn((Camera3d::default(), Camera { is_active: false, ..default() })).id();
        app.update();
        app.update();
        assert!(!app.world().get::<Camera>(world_cam).unwrap().is_active);
        let mut ui = app.world_mut().query_filtered::<Entity, With<MenuUiCamera>>();
        assert_eq!(ui.iter(app.world()).count(), 1, "one interface camera");
        // Something switches the world camera on while the menu is open: off again.
        app.world_mut().get_mut::<Camera>(world_cam).unwrap().is_active = true;
        app.update();
        assert!(!app.world().get::<Camera>(world_cam).unwrap().is_active);
        // New Game: the menu closes.
        app.world_mut().resource_mut::<nvf_play::main_menu::MainMenu>().open = false;
        app.update();
        assert!(app.world().get::<Camera>(world_cam).unwrap().is_active, "on again at the start of the next frame");
        assert!(!app.world().get::<Camera>(off_cam).unwrap().is_active, "a camera that was off stays off");
        assert_eq!(ui.iter(app.world()).count(), 0, "the interface camera is gone");
    }

    #[test]
    fn only_legacy_gl_new_game_intro_holds_the_view() {
        assert!(intro_cover(true, true, false, false));
        assert!(!intro_cover(false, true, false, false));
        assert!(!intro_cover(true, false, false, false));
        assert!(!intro_cover(true, true, true, false));
        assert!(!intro_cover(true, true, false, true));
    }

    #[test]
    fn no_menu_leaves_the_view_alone() {
        let mut app = App::new();
        app.add_plugins(MenuViewPlugin);
        let cam = app.world_mut().spawn((Camera3d::default(), Camera::default())).id();
        app.update();
        assert!(app.world().get::<Camera>(cam).unwrap().is_active);
    }
}
