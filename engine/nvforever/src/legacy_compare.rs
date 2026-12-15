//! E024 fixed-save comparison. Observe normal play; never change pacing,
//! simulation, visibility or game time to obtain a sample.
use crate::{
    frame_pace::FramePace, frame_telemetry::stats::PhaseStats, pipeline_gate::PipelineGate,
    sky::SkyState, world::Streamer,
};
use bevy::{camera::visibility::VisibleEntities, prelude::*};
use nvf_play::{control::PlayerControl, loading::Loading, pause::Paused, PlayState};
use std::{
    any::TypeId,
    hash::{Hash, Hasher},
    time::{Duration, Instant},
};

pub fn install(app: &mut App, load_start: Instant) {
    let home = bevy::pbr::nvf_legacy_home_timing();
    let mode = std::env::var("NVF_LEGACY_COMPARE").unwrap_or_default();
    if home && !mode.is_empty() {
        warn!("E025 home timing conflicts with E024 comparison");
        return;
    }
    let mode = if home { "HOME".to_string() } else { mode };
    if !matches!(mode.as_str(), "R" | "L" | "P" | "D" | "HOME")
        || bevy::pbr::nvf_renderer() != bevy::pbr::NvfRenderer::Legacy
    {
        return;
    }
    info!(
        "E024 trial mode={mode} depth_policy={:?} first_to_first wait=5s min=30s/200 max=90s",
        bevy::pbr::NvfDepthPolicy::current()
    );
    if home {
        info!("E025 home timing requested_premul={:?} enabled={} (actual draws reported separately)", std::env::var("NVF_LEGACY_PREMUL_LIT"), bevy::pbr::nvf_legacy_premul_lit());
    }
    app.insert_resource(Trial {
        home,
        first: Some(load_start),
        ..default()
    })
    .add_systems(First, observe.after(bevy::time::TimeSystems));
}

#[derive(Clone, Debug)]
struct Scene {
    camera: Entity,
    position: Vec3,
    direction: Quat,
    third_person: bool,
    fov: f32,
    pixels: UVec2,
    msaa: u32,
    pace: FramePace,
    weather: u32,
    previous_weather: Option<u32>,
    travel: u64,
    interior: Option<u32>,
    cells: u64,
    ring: usize,
}

impl Scene {
    fn changed(&self, next: &Self) -> Option<&'static str> {
        if self.interior != next.interior || self.cells != next.cells || self.travel != next.travel || self.ring != next.ring {
            Some("stream")
        } else if self.weather != next.weather || self.previous_weather != next.previous_weather {
            Some("weather")
        } else if self.pixels != next.pixels || self.msaa != next.msaa || self.pace != next.pace {
            Some("settings")
        } else if self.camera != next.camera
            || self.third_person != next.third_person
            || self.position.distance(next.position) > 1.0
            || self.direction.angle_between(next.direction).abs() > 0.002
            || (self.fov - next.fov).abs() > 0.0001
        {
            Some("camera")
        } else {
            None
        }
    }
}

#[derive(Resource, Default)]
struct Trial {
    home: bool,
    first: Option<Instant>,
    visible: Option<Instant>,
    previous: Option<Instant>,
    anchor: Option<(Instant, Scene)>,
    start: Option<Instant>,
    samples: PhaseStats,
    n: usize,
    approach_max: Duration,
    done: bool,
}

#[derive(Debug, PartialEq)]
enum Event {
    Wait,
    Begin,
    Complete,
    Invalid(&'static str),
}

impl Trial {
    fn step(&mut self, now: Instant, visible: bool, scene: Result<Scene, &'static str>) -> Event {
        let first = *self.first.get_or_insert(now);
        let dt = now - self.previous.replace(now).unwrap_or(now);
        if visible {
            self.visible.get_or_insert(now);
        }
        if self
            .visible
            .is_some_and(|t| now - t > Duration::from_secs(90))
        {
            return Event::Invalid("timeout");
        }
        if self.visible.is_none() && now - first > Duration::from_secs(300) {
            return Event::Invalid("loading-timeout");
        }
        if self.start.is_none() && self.visible.is_some_and(|t| now > t) {
            self.approach_max = self.approach_max.max(dt);
        }
        let current = match scene {
            Err(why) => {
                if self.start.is_some() {
                    return Event::Invalid(why);
                }
                self.anchor = None;
                return Event::Wait;
            }
            Ok(s) => s,
        };
        let (since, anchor) = self.anchor.get_or_insert_with(|| (now, current.clone()));
        if let Some(why) = anchor.changed(&current) {
            if self.start.is_some() {
                return Event::Invalid(why);
            }
            self.anchor = Some((now, current));
            return Event::Wait;
        }
        if let Some(start) = self.start {
            self.samples.record(Some(dt.as_nanos() as u64));
            self.n += 1;
            if now - start >= Duration::from_secs(30) && self.n >= 200 {
                return Event::Complete;
            }
        } else if now - *since >= Duration::from_secs(5) {
            self.start = Some(now);
            return Event::Begin;
        }
        Event::Wait
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn observe(
    mut trial: ResMut<Trial>,
    mut cells: Local<Vec<(i32, i32)>>,
    cameras: Query<
        (
            Entity,
            &Camera,
            &GlobalTransform,
            &Projection,
            &Msaa,
            &VisibleEntities,
        ),
        crate::fly::WorldCamera,
    >,
    stream: Res<Streamer>,
    gate: Res<PipelineGate>,
    sky: Res<SkyState>,
    pace: Res<FramePace>,
    play: Res<State<PlayState>>,
    pause: Res<Paused>,
    control: Res<PlayerControl>,
    loading: Res<Loading>,
    counts: crate::stress_sample::LoadedCounts,
    frame: Res<bevy::diagnostic::FrameCount>,
) {
    if trial.done {
        return;
    }
    let now = Instant::now();
    let visible = !loading.unseen_frames() && *play.get() == PlayState::Playing && !pause.0;
    let mut meshes = 0;
    let scene = (|| {
        if !visible {
            return Err("loading/menu");
        }
        if !stream.settled
            || (trial.home && stream.interior.is_none())
            || (!trial.home && (stream.loaded.is_empty() || stream.interior.is_some()))
            || !stream.fades.is_empty()
            || !stream.spawning.is_empty()
            || !stream.dying.is_empty()
            || !stream.waiting.is_empty()
            || loading.render_busy
            || loading.actors_busy
        {
            return Err("stream");
        }
        if gate.frames() == 0 || gate.busy() != 0 || loading.pipelines_busy {
            return Err("pipelines");
        }
        let (camera, view, transform, projection, msaa, visible) =
            cameras.single().map_err(|_| "camera")?;
        let Projection::Perspective(lens) = projection else {
            return Err("projection");
        };
        if !view.is_active {
            return Err("camera");
        }
        let pixels = view.physical_viewport_size().ok_or("viewport")?;
        meshes = visible.len(TypeId::of::<Mesh3d>());
        if meshes == 0 {
            return Err("visibility");
        }
        cells.clear();
        cells.extend(stream.loaded.keys().copied());
        cells.sort_unstable();
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        cells.hash(&mut hash);
        Ok(Scene {
            camera,
            position: transform.translation(),
            direction: transform.rotation(),
            third_person: control.third_person_view(),
            fov: lens.fov,
            pixels,
            msaa: msaa.samples(),
            pace: *pace,
            weather: sky.weather.form_id,
            previous_weather: sky.prev.as_ref().map(|w| w.form_id),
            travel: stream.travels,
            interior: stream.interior,
            cells: hash.finish(),
            ring: counts.read().ring_refs,
        })
    })();
    let waiting = scene.as_ref().err().copied();
    let event = trial.step(now, visible, scene);
    if event == Event::Wait {
        return;
    }
    let age = (now - trial.first.unwrap()).as_secs_f64();
    let load = trial
        .visible
        .map(|t| (t - trial.first.unwrap()).as_secs_f64());
    let experiment = if trial.home { "E025 HOME" } else { "E024" };
    info!("{experiment} window {event:?} frame={} age_s={age:.3} first_play_s={load:?} before_window_max_ms={:.2} day={} hour={:.5} weather_fade={:.4} visible_meshes={meshes} cells={} pending={} waiting={waiting:?} anchor={:?}",
        frame.0, trial.approach_max.as_secs_f64()*1000.0, sky.days_passed, sky.hour, sky.fade,
        stream.loaded.len(), gate.busy(), trial.anchor.as_ref().map(|(_, scene)| scene));
    if event == Event::Begin {
        return;
    }
    trial.done = true;
    if event == Event::Complete {
        let seconds = (now - trial.start.unwrap()).as_secs_f64();
        let s = trial.samples.summary();
        info!("{experiment} stable n={} seconds={seconds:.4} fps={:.3} p50_ms={:.3} p95_ms={:.3} p99_ms={:.3} p99_descriptive={} worst_ms={:.3} over100ms={}",
            s.samples, s.samples as f64/seconds, s.p50_ms.unwrap(), s.p95_ms.unwrap(), s.p99_ms.unwrap(),
            s.samples < 1000, s.worst_ms.unwrap(), s.above_100_ms);
    } else {
        warn!(
            "{experiment} invalid window n={} reason={event:?}, no stable result",
            trial.n
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        Scene {
            camera: Entity::PLACEHOLDER,
            position: Vec3::ZERO,
            direction: Quat::IDENTITY,
            third_person: false,
            fov: 1.0,
            pixels: UVec2::new(1280, 800),
            msaa: 1,
            pace: FramePace {
                sync: default(),
                cap: 0,
            },
            weather: 1,
            previous_weather: None,
            travel: 0,
            interior: None,
            cells: 5,
            ring: 9,
        }
    }

    #[test]
    fn e025_home_rejects_interior_change() {
        let start = Instant::now();
        let mut trial = Trial { home: true, ..default() };
        let room = Scene { interior: Some(1), ..scene() };
        assert_eq!(trial.step(start, true, Ok(room.clone())), Event::Wait);
        assert_eq!(trial.step(start + Duration::from_secs(5), true, Ok(room.clone())), Event::Begin);
        assert_eq!(trial.step(start + Duration::from_secs(6), true,
            Ok(Scene { interior: Some(2), ..room })), Event::Invalid("stream"));
        assert_eq!(trial.n, 0);
    }

    #[test]
    fn e024_wait_for_both_bounds_and_keep_the_slowest_frame() {
        let start = Instant::now();
        let mut trial = Trial::default();
        assert_eq!(trial.step(start, false, Err("loading/menu")), Event::Wait);
        let at = |s| start + Duration::from_secs(s);
        trial.step(at(2), true, Ok(scene()));
        trial.step(at(6), true, Err("pipelines"));
        assert_eq!(trial.step(at(7), true, Ok(scene())), Event::Wait);
        assert_eq!(trial.step(at(12), true, Ok(scene())), Event::Begin);
        for n in 1..=200 {
            let time = at(12) + Duration::from_millis(150 * n + 500);
            assert_eq!(
                trial.step(time, true, Ok(scene())),
                if n == 200 {
                    Event::Complete
                } else {
                    Event::Wait
                }
            );
        }
        let s = trial.samples.summary();
        assert_eq!(
            (s.samples, s.p50_ms, s.p99_ms, s.worst_ms),
            (200, Some(150.0), Some(150.0), Some(650.0))
        );
    }

    #[test]
    fn e024_unstable_views_never_publish_a_partial_result() {
        for (next, reason) in [
            (Err("loading/menu"), "loading/menu"),
            (
                Ok(Scene {
                    position: Vec3::X * 5.0,
                    ..scene()
                }),
                "camera",
            ),
            (Ok(Scene { ring: 1, ..scene() }), "stream"),
            (
                Ok(Scene {
                    cells: 6,
                    ..scene()
                }),
                "stream",
            ),
            (Ok(Scene { msaa: 4, ..scene() }), "settings"),
            (
                Ok(Scene {
                    weather: 7,
                    ..scene()
                }),
                "weather",
            ),
        ] {
            let mut trial = Trial::default();
            let start = Instant::now();
            trial.step(start, true, Ok(scene()));
            assert_eq!(
                trial.step(start + Duration::from_secs(5), true, Ok(scene())),
                Event::Begin
            );
            assert_eq!(
                trial.step(start + Duration::from_secs(6), next.is_ok(), next),
                Event::Invalid(reason)
            );
            assert_eq!(trial.n, 0);
        }
        let mut trial = Trial::default();
        let start = Instant::now();
        trial.step(start, true, Err("pipelines"));
        assert_eq!(
            trial.step(start + Duration::from_secs(91), true, Err("pipelines")),
            Event::Invalid("timeout")
        );
    }
}
