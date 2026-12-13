//! [design, #2685; docs/spec-notes/idles.md section 10] ANIO attachments use the
//! placed-model rig, material and particle players with the actor idle's external KF.
//! Attach at Prn (root fallback), remove on replacement, retain held CLAMP effects.

use crate::idles::{ActorIdle, IdleSlot, PlayerIdles, Playing};
use crate::limbs::ActorRig;
use crate::player_body::{arms_material, PlayerBody, PlayerThirdLayer};
use crate::world::WorldData;
use bevy::camera::visibility::RenderLayers;
use bevy::math::Affine3A;
use bevy::prelude::*;
use nvf_assets::actor::rigid_local;
use nvf_assets::anim_play::{BoundClip, Clip, Playing as ModelPlaying};
use nvf_assets::model::ModelCtx;
use std::collections::HashMap;
use std::sync::Arc;

/// [design] Player-held ANIO entities tracked per rig (first-person / third-person).
struct PlayerHeld {
    rig_root: Entity,
    serial: u32,
    entities: Vec<Entity>,
}

/// The animated objects by the IDLE they go with: (editor ID, model) of each.
#[derive(Resource, Default)]
pub struct AnimObjects {
    by_idle: HashMap<u32, Vec<(String, String)>>,
    player_first: Option<PlayerHeld>,
    player_third: Option<PlayerHeld>,
    stats: Stats,
    startup: Option<String>,
}

#[derive(Debug, Default, Clone, Copy)]
struct Stats {
    /// Objects drawn on actors, idles that had objects, objects whose model did not load
    /// or whose bone the skeleton lacks.
    drawn: u32,
    idles: u32,
    failed: u32,
}

impl AnimObjects {
    pub fn build(world: &WorldData) -> AnimObjects {
        let mut issues = fnv_sim::extract::Issues::default();
        let all = fnv_actor::idle::anim_objects(world.lo, world.schema, &mut issues);
        let mut by_idle: HashMap<u32, Vec<(String, String)>> = HashMap::new();
        let mut usable = 0;
        for a in &all {
            if let (Some(idle), Some(model)) = (a.idle, a.model.clone()) {
                by_idle.entry(idle.0).or_default().push((a.edid.clone().unwrap_or_else(|| a.id.to_string()), model));
                usable += 1;
            }
        }
        let startup = format!("anim objects: {} records, {usable} with an idle and a model, for {} idles", all.len(), by_idle.len());
        AnimObjects { by_idle, player_first: None, player_third: None, stats: Stats::default(), startup: Some(startup) }
    }
}

/// [design, #2685] Complete attachment roots, owned by one idle slot serial.
#[derive(Component)]
pub struct HeldObjects {
    serial: u32,
    entities: Vec<Entity>,
}

/// [design, #2685] Sample the exact end as well as the start of a held CLAMP idle.
fn clip_time(p: &Playing<Arc<BoundClip>>) -> f32 {
    p.clip.clip.start + p.play.time().min(p.play.keys.length)
}

fn player_clip_time(p: &Playing<Arc<Clip>>) -> f32 {
    p.clip.start + p.play.time().min(p.play.keys.length)
}

/// [design, #2685] Keep outgoing props during the existing cross-fade, then remove
/// them when that idle disappears from the slot.
fn attachment_idle<'a>(idle: Option<&'a ActorIdle>, objects: &AnimObjects) -> Option<&'a Playing<Arc<BoundClip>>> {
    let has = |p: &&Playing<Arc<BoundClip>>| p.group.is_none() && objects.by_idle.contains_key(&p.idle);
    idle.and_then(|i| i.0.cur.as_ref().filter(has).or(i.0.prev.as_ref().filter(has)))
}

fn player_attachment_idle<'a>(slot: &'a IdleSlot<Arc<Clip>>, by_idle: &HashMap<u32, Vec<(String, String)>>) -> Option<&'a Playing<Arc<Clip>>> {
    let has = |p: &&Playing<Arc<Clip>>| p.group.is_none() && by_idle.contains_key(&p.idle);
    slot.cur.as_ref().filter(has).or(slot.prev.as_ref().filter(has))
}

#[derive(Clone)]
enum AttachLayer {
    World,
    PlayerFirst,
    PlayerThird(RenderLayers),
}

/// Read the records once the world data is there.
pub fn read(mut a: ResMut<AnimObjects>, world: Res<WorldData>) {
    *a = AnimObjects::build(&world);
    if let Some(line) = a.startup.take() {
        info!("{line}");
    }
}

/// The bind transform an object hung from `b` misses while the idle `clip` plays: the
/// node's own bind (local to its parent) when `b` is the clip's accumulation root, which
/// the animator holds at the identity (anim_blend.rs, actors.md §7.2); else the identity.
/// The objects hung from `Bip01` were made against its bind: `aogenericmeal.nif` and
/// `aostudenttestpaper.nif` hold the plate and the paper 42 and 51 units along their
/// root's axes, which only that bind (turned 90° and 67.8 up) puts in front of the
/// seated actor at the table's height; under the identity the plate lay on the floor
/// at his side (#3610) [observed: `fnvtool nif decode` of the two and of
/// `characters\_male\skeleton.nif`; hypothesis: the original hangs them from the bind].
fn held_root_bind(skel: &nvf_assets::actor::PreparedSkeleton, b: usize, clip: &nvf_assets::anim_play::Clip) -> Affine3A {
    let held = clip.accum_root.as_deref().is_some_and(|r| skel.names.get(b).and_then(|n| n.as_deref()).is_some_and(|n| n.eq_ignore_ascii_case(r)));
    if !held {
        return Affine3A::IDENTITY;
    }
    let Some(&world) = skel.bind_world.get(b) else { return Affine3A::IDENTITY };
    match skel.parents.get(b).copied().flatten().and_then(|p| skel.bind_world.get(p)) {
        Some(parent) => parent.inverse() * world,
        None => world,
    }
}

/// [design, #2685] Spawn one complete ANIO tree under Prn, falling back to root.
#[allow(clippy::too_many_arguments)]
fn attach_model(
    commands: &mut Commands, rig: &ActorRig, prepared: &nvf_assets::model::PreparedModel,
    model: &str, clip: &Arc<nvf_assets::anim_play::Clip>, prn: Option<&str>, time: f32,
    layer: AttachLayer, materials: Option<&mut Assets<nvf_assets::NifMaterial>>,
) -> Option<(Entity, HashMap<String, Entity>, String)> {
    let found = prn.and_then(|name| {
        rig.skel
            .by_name
            .get(name)
            .or_else(|| rig.skel.by_name.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v))
    }).copied();
    if let (Some(name), None) = (prn, found) {
        warn!("anim object: {model}: its parent node {name} is not in the skeleton; hung from the root");
    }
    let b = found.unwrap_or(0);
    let &parent = rig.nodes.get(b)?;
    let bone_name = rig.skel.names[b].clone().unwrap_or_else(|| "<root>".into());
    let local = held_root_bind(&rig.skel, b, clip) * rigid_local(&rig.skel, b, &prepared.root, &Affine3A::IDENTITY);
    let part = prepared.rig.as_ref()?;
    // [design, #2685] Preparation also expands tracks to shapes sharing properties.
    let drawn_clip = part.idle.as_ref().unwrap_or(clip);
    let (root, _, nodes, all_entities) = part.spawn_indexed(commands, parent, Transform::from_matrix(Mat4::from(local)), model, 0.0, Some(drawn_clip));
    if bevy::pbr::nvf_renderer() == bevy::pbr::NvfRenderer::Legacy && is_reflectron(model)
        && std::env::var("NVF_LEGACY_CREATOR_TRACE").is_ok_and(|v| v == "1")
    {
        for shape in &part.shapes {
            if let Some(&e) = all_entities.get(shape.node) { commands.entity(e).insert(ReflectronPart); }
        }
    }
    match layer {
        AttachLayer::World => {}
        AttachLayer::PlayerFirst => {
            let arms = RenderLayers::layer(crate::sky::ARMS_LAYER);
            for &entity in &all_entities {
                commands.entity(entity).insert(arms.clone());
            }
            if let Some(mats) = materials {
                for s in &part.shapes {
                    if let Some(&entity) = all_entities.get(s.node) {
                        let mat = arms_material(mats, &s.material);
                        commands.entity(entity).insert(MeshMaterial3d(mat));
                    }
                }
            }
        }
        AttachLayer::PlayerThird(third_layer) => {
            for &entity in &all_entities {
                commands.entity(entity).insert((third_layer.clone(), PlayerThirdLayer));
            }
        }
    }
    let mut player = ModelPlaying::new(model, drawn_clip, |name| nodes.get(name).copied());
    player.time = time;
    player.held = true;
    commands.entity(root).insert(player);
    if prepared.particles {
        commands.entity(root).insert((
            crate::particles::ModelEmitter::placed(model, rig.reference),
            crate::particles::IdleParticleRig { nodes: nodes.clone(), clip: clip.clone() },
        ));
    }
    Some((root, nodes, bone_name))
}

#[derive(Component)]
pub(crate) struct ReflectronPart;

fn is_reflectron(model: &str) -> bool {
    model.rsplit(['\\', '/']).next().is_some_and(|n| n.eq_ignore_ascii_case("nvpropreflectron.nif"))
}

// Rank winning ANIO/IDLE relationships, not filenames alone. The stock
// prop can be shared by unrelated idles. Equal conflicting winners fail closed.
fn reflectron_candidate(objects: &AnimObjects, mut mirror_idle: impl FnMut(u32) -> bool) -> Result<(u32, String), &'static str> {
    let mut best: Option<(u8, u32, &str)> = None;
    let mut conflict = false;
    for (&idle, entries) in &objects.by_idle {
        let linked = mirror_idle(idle);
        for (edid, model) in entries {
            let named = edid.eq_ignore_ascii_case("VAODocGiveReflectron");
            let prop = edid.eq_ignore_ascii_case("NVPropReflectron") || is_reflectron(model);
            if !(named || prop || linked) { continue; }
            let score = 4 * u8::from(named) + 2 * u8::from(linked) + u8::from(prop);
            if let Some((rank, id, path)) = best {
                if score < rank { continue; }
                if score == rank {
                    conflict |= id != idle || !path.replace('/', "\\").eq_ignore_ascii_case(&model.replace('/', "\\"));
                    continue;
                }
            }
            best = Some((score, idle, model));
            conflict = false;
        }
    }
    if conflict { return Err("conflicting-winners"); }
    best.map(|(_, id, path)| (id, path.to_owned())).ok_or("missing-anio")
}

#[derive(Default)]
pub(crate) struct ReflectronWarmup {
    started: bool,
    attempts: u8,
    retry_at: f64,
    session_seen: bool,
    done: bool,
    candidate: Option<(u32, String, String)>,
    prepared: Option<Arc<nvf_assets::model::PreparedModel>>,
    deadline: Option<f64>,
    creator_root: Option<Entity>,
}

/// The stock menu also sets NewGame. A direct start or a skipped intro may
/// have no menu/film frame. Never depend on seeing both signals at once.
fn can_prefetch(new_game: bool, menu: bool, film: bool) -> bool { new_game || menu || film }

#[allow(clippy::too_many_arguments)]
pub fn prewarm_reflectron(
    objects: Res<AnimObjects>,
    world: Res<WorldData>,
    new_game: Option<Res<nvf_play::script::NewGame>>,
    menu: Option<Res<nvf_play::main_menu::MainMenu>>,
    intro: Option<Res<nvf_play::intro::Intro>>,
    script: Option<Res<nvf_play::script::ScriptState>>,
    real: Res<Time<Real>>,
    cameras: Query<(Entity, &Camera), With<nvf_play::PlayerCamera>>,
    body: Option<Res<PlayerBody>>,
    shapes: Query<(&Mesh3d, &MeshMaterial3d<nvf_assets::NifMaterial>)>,
    mirror: Query<Entity, With<ReflectronPart>>,
    mut parts: ResMut<nvf_assets::actor::ActorParts>,
    mut models: ModelCtx,
    request: Option<ResMut<bevy::pbr::NvfLegacyMaterialPrewarm>>,
    mut state: Local<ReflectronWarmup>,
) {
    if bevy::pbr::nvf_renderer() != bevy::pbr::NvfRenderer::Legacy || state.done {
        return;
    }
    let Some(mut request) = request else { return };
    let menu_open = menu.as_deref().is_some_and(|m| m.open);
    let film = intro.as_deref().is_some_and(|i| i.new_game_pending() || (i.is_playing() && !i.playing_script_film()));
    if !state.started {
        if !can_prefetch(new_game.is_some(), menu_open, film) { return; }
        request.trace = std::env::var("NVF_LEGACY_CREATOR_TRACE").is_ok_and(|v| v == "1");
        state.started = true;
    }
    let now = real.elapsed_secs_f64();
    let view = cameras.single().ok().filter(|(_, c)| c.is_active && !film && !menu_open).map(|(e, _)| e.into());
    if view.is_some() && state.deadline.is_none() { state.deadline = Some(now + 120.0); }
    if script.as_deref().and_then(|s| s.rt.as_ref()).is_some_and(|rt| rt.restored_from_save)
        || state.deadline.is_some_and(|deadline| now >= deadline)
    {
        *request = default();
        state.prepared = None;
        state.done = true;
        return;
    }
    if request.view != view { request.view = view; }
    // A modded/ambiguous mirror must never suppress creator preparation.
    if let Some((root, entities)) = body.as_deref().and_then(PlayerBody::creator_shapes)
        .filter(|(root, _)| state.creator_root != Some(*root))
    {
        let mut creator = Vec::new();
        let mut tracked = Vec::new();
        for entity in entities {
            let Ok((mesh, material)) = shapes.get(entity) else { continue };
            let pair = (mesh.id(), material.id().untyped());
            if !creator.contains(&pair) {
                creator.push(pair);
                if request.trace { tracked.push((entity.into(), true)); }
            }
            if creator.len() == bevy::pbr::NvfLegacyMaterialPrewarm::MAX_CREATOR { break; }
        }
        if !creator.is_empty() {
            state.creator_root = Some(root);
            request.creator = creator;
            request.observed.retain(|&(_, creator)| !creator);
            request.observed.extend(tracked);
        }
    }
    if request.trace {
        for entity in mirror.iter().take(bevy::pbr::NvfLegacyMaterialPrewarm::MAX_PAIRS) {
            let observed = (entity.into(), false);
            if request.observed.len() < 32 && !request.observed.contains(&observed) {
                request.observed.push(observed);
            }
        }
    }
    let game = script.as_deref().and_then(|s| s.rt.as_ref()).map(|r| &r.game);
    // Session overrides become authoritative once the game exists. Revalidate
    // even a successful raw-record warmup, independently of the retry budget.
    let session_start = game.is_some() && !state.session_seen;
    if session_start {
        state.session_seen = true;
        state.attempts = 0;
    }
    if session_start || (state.prepared.is_none() && state.candidate.is_none()
        && state.attempts < 6 && now >= state.retry_at) {
        state.attempts += 1;
        state.retry_at = now + 0.25 * f64::from(state.attempts);
        let fields = |idle| {
            let (pi, rec) = fnv_world::fields::winner(world.lo, idle)?;
            fnv_world::fields::Fields::new(rec, pi, world.schema).ok()
        };
        let found = reflectron_candidate(&objects, |id| fields(id).and_then(|f| f.string(b"EDID"))
            .is_some_and(|s| s.eq_ignore_ascii_case("VCG01DocGiveMirror")))
            .and_then(|(idle, model)| {
                let kf = match game {
                    Some(game) => crate::idles::clip_path(game, fnv_sim::FormId(idle)),
                    None => fields(idle).and_then(|f| f.string(b"MODL")).map(|m| fnv_actor::idle::meshes_path(&m)),
                }.filter(|p| p.to_ascii_lowercase().ends_with(".kf")).ok_or("missing-kf")?;
                Ok((idle, model, kf))
            });
        if request.trace {
            info!("PERF-009 mirror attempt={} session={} result={:?}", state.attempts, game.is_some(), found.as_ref().map(|r| r.0));
        }
        let candidate = found.ok();
        if candidate != state.candidate {
            state.prepared = None;
            request.pairs.clear();
            state.candidate = candidate;
        }
    }
    if state.prepared.is_some() { return; }
    let Some((idle, model, kf)) = state.candidate.as_ref() else { return };
    let mut ctx = nvf_assets::actor::ActorCtx { cache: &mut parts, models: &mut models };
    if !ctx.clip_ready(kf) { return; }
    let Some(clip) = ctx.clip(kf) else {
        if request.trace { info!("PERF-009 prefetch no clip"); }
        state.candidate = None;
        return;
    };
    let Some(result) = ctx.models.prefetch_idle_model(model, *idle, kf, clip) else { return };
    let Some(prepared) = result else {
        state.candidate = None;
        if request.trace { info!("PERF-009 prefetch no model"); }
        return;
    };
    let Some(rig) = &prepared.rig else {
        state.candidate = None;
        if request.trace { info!("PERF-009 prefetch no rig"); }
        return;
    };
    for shape in &rig.shapes {
        let pair = (shape.mesh.id(), shape.material.id().untyped());
        if !request.pairs.contains(&pair) { request.pairs.push(pair); }
        if request.pairs.len() == bevy::pbr::NvfLegacyMaterialPrewarm::MAX_PAIRS { break; }
    }
    if request.trace {
        info!("PERF-009 reflectron prepared t={now:.3}s pairs={} active_view={}", request.pairs.len(), view.is_some());
    }
    state.prepared = Some(prepared);
}

/// [design, #2685] Attach full model hierarchies and synchronize to the idle clock.
#[allow(clippy::too_many_arguments)]
pub fn hold(
    mut commands: Commands,
    mut objects: ResMut<AnimObjects>,
    mut models: ModelCtx,
    actors: Query<(Entity, &ActorRig, Option<&ActorIdle>, Option<&HeldObjects>)>,
    player_body: Option<Res<PlayerBody>>,
    player_idles: Option<Res<PlayerIdles>>,
    mut players: Query<&mut ModelPlaying>,
) {
    for (e, rig, idle, held) in &actors {
        let playing = attachment_idle(idle, &objects);
        let want = playing.map(|p| (p.idle, p.serial));
        if held.map(|h| h.serial) == want.map(|w| w.1) {
            if let (Some(h), Some(p)) = (held, playing) {
                for &root in &h.entities {
                    if let Ok(mut player) = players.get_mut(root) {
                        player.time = clip_time(p);
                    }
                }
            }
            continue;
        }
        if let Some(h) = held {
            for &root in &h.entities {
                commands.entity(root).despawn();
            }
            commands.entity(e).remove::<HeldObjects>();
        }
        let (Some((idle, serial)), Some(p)) = (want, playing) else { continue };
        objects.stats.idles += 1;
        let mut entities = Vec::new();
        for (edid, model) in objects.by_idle[&idle].clone() {
            let clip = &p.clip.clip;
            let source = if bevy::pbr::nvf_renderer() == bevy::pbr::NvfRenderer::Legacy { p.file() } else { None };
            let Some(prepared) = models.model_for_idle_source(&model, idle, clip, source) else {
                objects.stats.failed += 1;
                continue;
            };
            let Some(part) = &prepared.rig else {
                objects.stats.failed += 1;
                continue;
            };
            let strings = models.node_strings(&model, "Prn");
            let prn = part.nodes.first().and_then(|n| n.name.as_ref()).and_then(|name| strings.get(name));
            let Some((root, nodes, bone_name)) = attach_model(&mut commands, rig, &prepared, &model, clip, prn.map(String::as_str), clip_time(p), AttachLayer::World, None) else { continue };
            for (name, _) in clip.tracks.iter().filter(|(name, _)| nodes.contains_key(name)) {
                info!("anim object: {:08X} {edid} node {name} follows the idle's track", rig.reference);
            }
            entities.push(root);
            objects.stats.drawn += 1;
            info!("anim object: {:08X} holds {model} on {bone_name} ({edid}, idle {idle:08X})", rig.reference);
        }
        commands.entity(e).insert(HeldObjects { serial, entities });
    }
    // [design] Player ANIOs on both first-person and third-person rigs (`PlayerIdles`).
    let objects = &mut *objects;
    for first in [true, false] {
        let held = if first { &mut objects.player_first } else { &mut objects.player_third };
        let rig = player_body.as_deref().and_then(|b| b.script_rig(first));
        let playing = player_idles.as_deref().and_then(|pi| {
            let slot = if first { &pi.first } else { &pi.third };
            player_attachment_idle(slot, &objects.by_idle)
        });
        let want = rig.as_ref().zip(playing).map(|((rig_root, _), p)| (*rig_root, p.idle, p.serial));
        if held.as_ref().map(|h| (h.rig_root, h.serial)) == want.map(|(r, _, s)| (r, s)) {
            if let (Some(h), Some(p)) = (held.as_ref(), playing) {
                for &root in &h.entities {
                    if let Ok(mut player) = players.get_mut(root) {
                        player.time = player_clip_time(p);
                    }
                }
            }
            continue;
        }
        if let Some(h) = held.take() {
            for root in h.entities {
                commands.entity(root).try_despawn();
            }
        }
        let (Some((rig_root, rig)), Some(p)) = (rig, playing) else { continue };
        let idle = p.idle;
        let serial = p.serial;
        objects.stats.idles += 1;
        let mut entities = Vec::new();
        let layer = if first {
            AttachLayer::PlayerFirst
        } else {
            AttachLayer::PlayerThird(player_body.as_deref().map_or_else(|| RenderLayers::layer(crate::sky::BODY_LAYER), PlayerBody::third_person_layer))
        };
        for (edid, model) in objects.by_idle[&idle].clone() {
            let clip = &p.clip;
            let source = if bevy::pbr::nvf_renderer() == bevy::pbr::NvfRenderer::Legacy { p.file() } else { None };
            let Some(prepared) = models.model_for_idle_source(&model, idle, clip, source) else {
                objects.stats.failed += 1;
                continue;
            };
            let Some(part) = &prepared.rig else {
                objects.stats.failed += 1;
                continue;
            };
            let strings = models.node_strings(&model, "Prn");
            let prn = part.nodes.first().and_then(|n| n.name.as_ref()).and_then(|name| strings.get(name));
            let Some((root, nodes, bone_name)) = attach_model(
                &mut commands,
                &rig,
                &prepared,
                &model,
                clip,
                prn.map(String::as_str),
                player_clip_time(p),
                layer.clone(),
                Some(&mut models.materials),
            ) else {
                continue;
            };
            for (name, _) in clip.tracks.iter().filter(|(name, _)| nodes.contains_key(name)) {
                info!("anim object: player ({}) {edid} node {name} follows the idle's track", if first { "first-person" } else { "third-person" });
            }
            entities.push(root);
            objects.stats.drawn += 1;
            info!("anim object: player ({}) holds {model} on {bone_name} ({edid}, idle {idle:08X})", if first { "first-person" } else { "third-person" });
        }
        *held = Some(PlayerHeld { rig_root, serial, entities });
    }
}

pub fn report(mut exit: MessageReader<AppExit>, objects: Res<AnimObjects>) {
    if exit.read().next().is_none() {
        return;
    }
    let s = objects.stats;
    info!("anim objects summary: {} objects drawn for {} idles played, {} could not be drawn", s.drawn, s.idles, s.failed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::{system::RunSystemOnce, world::CommandQueue};
    use fnv_actor::idle_play::{IdleKeys, IdlePlay};
    use fnv_nif::anim::{Channel, Sequence, Track, TrackData, ValueTrack};
    use nvf_assets::anim_play::Clip;
    use nvf_assets::model::{PreparedModel, Rig, RigNode, RigShape};

    #[test]
    fn prewarm_entry_points_include_menu_film_and_direct_start() {
        assert!(can_prefetch(false, true, false));
        assert!(can_prefetch(false, false, true));
        assert!(can_prefetch(true, false, false));
        assert!(!can_prefetch(false, false, false));
    }

    #[test]
    fn prewarm_reflectron_requires_an_unambiguous_loaded_record() {
        let mut a = AnimObjects::default();
        assert!(reflectron_candidate(&a, |_| false).is_err());
        let path = "meshes\\props\\NVPropReflectron.nif".to_string();
        a.by_idle.insert(7, vec![("other edid".into(), path.clone())]);
        assert_eq!(reflectron_candidate(&a, |_| false), Ok((7, path.clone())));
        a.by_idle.insert(8, vec![("NVPropReflectron".into(), "meshes\\mod.nif".into())]);
        assert!(reflectron_candidate(&a, |_| false).is_err());
        assert_eq!(reflectron_candidate(&a, |id| id == 7), Ok((7, path)));
        a.by_idle.insert(9, vec![("VAODocGiveReflectron".into(), "x/mod.nif".into()),
            ("VAODocGiveReflectron".into(), "x/mod.nif".into())]);
        assert_eq!(reflectron_candidate(&a, |_| false), Ok((9, "x/mod.nif".into())));
        a.by_idle.get_mut(&9).unwrap().push(("VAODocGiveReflectron".into(), "y.nif".into()));
        assert_eq!(reflectron_candidate(&a, |_| false), Err("conflicting-winners"));
    }

    /// #3610: a meal hung from `Bip01`, the accumulation root the animator holds at the
    /// identity, gets `Bip01`'s bind back; a hand's object and a clip without that
    /// root do not.
    #[test]
    fn an_object_on_the_held_accumulation_root_gets_its_bind_back() {
        let turned = Affine3A::from_rotation_translation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Vec3::new(0.0, 0.657, 67.771));
        let hand = Affine3A::from_translation(Vec3::new(20.0, 0.0, 0.0));
        let skel = nvf_assets::actor::PreparedSkeleton {
            names: vec![Some("Scene Root".into()), Some("Bip01".into()), Some("Bip01 R Hand".into())],
            parents: vec![None, Some(0), Some(1)],
            bind_world: vec![Affine3A::IDENTITY, turned, turned * hand],
            ..default()
        };
        let clip = |accum: Option<&str>| Clip::from_sequence(&Sequence {
            block: 0, name: Some("SitTableChairEatA".into()), start_time: 0.0, stop_time: 1.0,
            frequency: 1.0, cycle_type: 0, accum_root_name: accum.map(String::from), text_keys: Vec::new(), tracks: Vec::new(),
        });
        let eat = clip(Some("Bip01"));
        assert!(held_root_bind(&skel, 1, &eat).abs_diff_eq(turned, 1e-5));
        assert_eq!(held_root_bind(&skel, 2, &eat), Affine3A::IDENTITY);
        assert_eq!(held_root_bind(&skel, 1, &clip(None)), Affine3A::IDENTITY);
        // The meal's authored root and node offset [observed: aogenericmeal.nif] land in
        // front of the seated actor at the table's height with the bind, on the floor
        // at his side without it.
        let root = Affine3A::from_mat3(Mat3::from_cols_array(&[
            -0.010611, 0.633814, 0.773413, -0.998467, -0.048737, 0.026242, 0.054326, -0.771949, 0.633359,
        ]).transpose());
        let meal = Vec3::new(-1.215, 41.551, 55.598);
        let placed = (held_root_bind(&skel, 1, &eat) * root).transform_point3(meal);
        assert!(placed.y > 60.0 && placed.z > 60.0 && placed.x.abs() < 5.0, "{placed}");
        let lost = root.transform_point3(meal);
        assert!(lost.z < 10.0, "{lost}");
    }

    #[test]
    fn idle_attaches_full_model_reaches_materials_holds_end_and_detaches_on_replacement() {
        let mut world = World::new();
        crate::particles::model_ctx_resources(&mut world);
        let bones: Vec<_> = (0..2).map(|_| world.spawn(Transform::IDENTITY).id()).collect();
        let skel = nvf_assets::actor::PreparedSkeleton {
            names: vec![Some("Root".into()), Some("OwnedBone".into())],
            by_name: HashMap::from([("Root".into(), 0), ("OwnedBone".into(), 1)]),
            bind_world: vec![Affine3A::IDENTITY; 2], ..default()
        };
        let rig = ActorRig { reference: 7, base: 8, body: 8, skeleton: "owned.nif".into(),
            skel: Arc::new(skel), nodes: bones.clone(), base_scale: 1.0 };
        let actor = world.spawn(rig.clone()).id();
        let mut seq = Sequence {
            block: 0, name: Some("OwnedIdle".into()), start_time: 0.0, stop_time: 2.0,
            frequency: 1.0, cycle_type: 2, accum_root_name: None, text_keys: Vec::new(),
            tracks: vec![Track {
                node_name: Some("OwnedGlow".into()), controller_type: Some("NiMaterialColorController".into()),
                controller_id: Some("SELF_ILLUM".into()), priority: Some(1), data: TrackData::Other("OwnedSynthetic".into()),
                bools: None, values: Some(ValueTrack::Point3(Channel::Static(Some([0.3, 0.5, 0.7])))), interpolator_id: None,
            }],
        };
        for (controller, id, value) in [
            ("NiAlphaController", "", 0.4),
            ("NiTextureTransformController", "0-0-TT_TRANSLATE_U", 0.25),
            ("NiTextureTransformController", "0-0-TT_TRANSLATE_V", 0.75),
            ("BSMaterialEmittanceMultController", "", 2.0),
        ] {
            seq.tracks.push(Track {
                node_name: Some("OwnedGlow".into()), controller_type: Some(controller.into()),
                controller_id: Some(id.into()), priority: Some(1), data: TrackData::Other("OwnedSynthetic".into()),
                bools: None, values: Some(ValueTrack::Float(Channel::Static(Some([value])))), interpolator_id: None,
            });
        }
        let clip = Arc::new(Clip::from_sequence(&seq));
        let prepared = PreparedModel { particles: true, root: Affine3A::IDENTITY, rig: Some(Rig {
            nodes: vec![
                RigNode { name: Some("Effects".into()), parent: None, local: Transform::IDENTITY, hidden: false, billboard: None },
                RigNode { name: Some("OwnedGlow".into()), parent: Some(0), local: Transform::IDENTITY, hidden: false, billboard: None },
            ],
            shapes: vec![RigShape { node: 1, mesh: default(), material: default(), skin: None, morph: None,
                look: ("OwnedGlow".into(), [0.0; 3], 1.0, 1.0), refraction: 0.0, animated: true, block: 0 }],
            idle: None, door: None, groups: Vec::new(), effect: None,
        }), ..default() };
        let mut queue = CommandQueue::default();
        let (root, nodes, bone) = attach_model(&mut Commands::new(&mut queue, &world), &rig, &prepared,
            "owned.nif", &clip, Some("OwnedBone"), 0.0, AttachLayer::World, None).unwrap();
        queue.apply(&mut world);
        assert_eq!(bone, "OwnedBone");
        assert_eq!(world.get::<ChildOf>(root).unwrap().parent(), bones[1]);
        assert!(world.get::<crate::particles::ModelEmitter>(root).is_some());
        let mats = world.get::<nvf_assets::material_anim::RigMaterials>(root).unwrap();
        let values = nvf_assets::material_anim::sample(&mats.slots, &mats.idle, 2.0, 2.0, false);
        assert_eq!(values[0].colour, [0.3, 0.5, 0.7]);
        assert_eq!(values[0].mult, 2.0);
        assert_eq!(values[0].alpha, 0.4);
        assert_eq!(values[0].uv, [0.25, 0.75]);
        let mut idle = ActorIdle::default();
        let bound = Arc::new(BoundClip::bind(clip.clone(), |_| None));
        let play = IdlePlay::new(IdleKeys::read(0.0, 2.0, &[]), Some(1)).clamped();
        let serial = idle.0.start_group(0, bound.clone(), play);
        let p = idle.0.cur.as_mut().unwrap();
        p.idle = 9;
        p.group = None;
        p.play.advance(100.0);
        world.insert_resource(AnimObjects { by_idle: HashMap::from([(9, vec![("Owned".into(), "owned.nif".into())])]), ..default() });
        world.entity_mut(actor).insert((idle, HeldObjects { serial, entities: vec![root] }));
        world.run_system_once(hold).unwrap();
        assert_eq!(world.get::<ModelPlaying>(root).unwrap().time, 2.0);
        world.get_mut::<ActorIdle>(actor).unwrap().0.start_group(1, bound, play);
        world.run_system_once(hold).unwrap();
        assert!(world.get_entity(root).is_err());
        assert!(world.get_entity(nodes["OwnedGlow"]).is_err());
        let (fallback, _, bone) = attach_model(&mut Commands::new(&mut queue, &world), &rig, &prepared,
            "owned.nif", &clip, Some("MissingBone"), 0.0, AttachLayer::World, None).unwrap();
        queue.apply(&mut world);
        assert_eq!(bone, "Root");
        assert_eq!(world.get::<ChildOf>(fallback).unwrap().parent(), bones[0]);
    }

    #[test]
    fn player_anio_attaches_with_first_and_third_person_layers_case_insensitive_prn_and_detaches() {
        let mut world = World::new();
        crate::particles::model_ctx_resources(&mut world);
        let mat_handle = world.resource_mut::<Assets<nvf_assets::NifMaterial>>().add(nvf_assets::nif_material(StandardMaterial::default()));
        let make_rig = |world: &mut World| {
            let bones: Vec<_> = (0..2).map(|_| world.spawn(Transform::IDENTITY).id()).collect();
            let skel = nvf_assets::actor::PreparedSkeleton {
                names: vec![Some("Scene Root".into()), Some("Bip01 R Hand".into())],
                by_name: HashMap::from([("Scene Root".into(), 0), ("Bip01 R Hand".into(), 1)]),
                bind_world: vec![Affine3A::IDENTITY; 2], ..default()
            };
            (bones[0], ActorRig { reference: fnv_sim::FormId::PLAYER_REF.0, base: fnv_sim::FormId::PLAYER_BASE.0, body: fnv_sim::FormId::PLAYER_BASE.0, skeleton: "player.nif".into(), skel: Arc::new(skel), nodes: bones, base_scale: 1.0 })
        };
        let third = make_rig(&mut world);
        let first = make_rig(&mut world);
        let first_hand = first.1.nodes[1];
        let third_hand = third.1.nodes[1];
        let seq = Sequence {
            block: 0, name: Some("PlayerUseItem".into()), start_time: 0.0, stop_time: 1.5,
            frequency: 1.0, cycle_type: 2, accum_root_name: None, text_keys: Vec::new(), tracks: Vec::new(),
        };
        let clip = Arc::new(Clip::from_sequence(&seq));
        let prepared = PreparedModel { particles: false, root: Affine3A::IDENTITY, rig: Some(Rig {
            nodes: vec![
                RigNode { name: Some("AnimObjectRoot".into()), parent: None, local: Transform::IDENTITY, hidden: false, billboard: None },
                RigNode { name: Some("ItemShape".into()), parent: Some(0), local: Transform::IDENTITY, hidden: false, billboard: None },
            ],
            shapes: vec![RigShape { node: 1, mesh: default(), material: mat_handle.clone(), skin: None, morph: None,
                look: ("ItemShape".into(), [0.0; 3], 1.0, 1.0), refraction: 0.0, animated: false, block: 0 }],
            idle: None, door: None, groups: Vec::new(), effect: None,
        }), ..default() };

        // Case-insensitive Prn match + PlayerFirst layer + first_person/shade_light material flags.
        let mut queue = CommandQueue::default();
        let (first_root, first_nodes, bone) = {
            let mut mats = world.remove_resource::<Assets<nvf_assets::NifMaterial>>().unwrap();
            let res = attach_model(&mut Commands::new(&mut queue, &world), &first.1, &prepared,
                "item.nif", &clip, Some("bip01 r hand"), 0.5, AttachLayer::PlayerFirst, Some(&mut mats)).unwrap();
            world.insert_resource(mats);
            res
        };
        queue.apply(&mut world);
        assert_eq!(bone, "Bip01 R Hand");
        assert_eq!(world.get::<ChildOf>(first_root).unwrap().parent(), first_hand);
        let shape_e = first_nodes["ItemShape"];
        assert_eq!(world.get::<RenderLayers>(shape_e).unwrap(), &RenderLayers::layer(crate::sky::ARMS_LAYER));
        let shape_mat = world.get::<MeshMaterial3d<nvf_assets::NifMaterial>>(shape_e).unwrap().0.clone();
        let mat = world.resource::<Assets<nvf_assets::NifMaterial>>().get(&shape_mat).unwrap();
        assert!(mat.extension.first_person && mat.extension.shade_light, "1st-person ANIO must use arms_material flags");

        // PlayerThird layer + PlayerThirdLayer marker.
        let (third_root, third_nodes, _) = attach_model(&mut Commands::new(&mut queue, &world), &third.1, &prepared,
            "item.nif", &clip, Some("Bip01 R Hand"), 0.5, AttachLayer::PlayerThird(RenderLayers::layer(crate::sky::BODY_LAYER)), None).unwrap();
        queue.apply(&mut world);
        assert_eq!(world.get::<ChildOf>(third_root).unwrap().parent(), third_hand);
        assert_eq!(world.get::<RenderLayers>(third_nodes["ItemShape"]).unwrap(), &RenderLayers::layer(crate::sky::BODY_LAYER));
        assert!(world.get::<PlayerThirdLayer>(third_nodes["ItemShape"]).is_some());

        // Hold system updates ModelPlaying::time and despawns cleanly when PlayerIdles clears.
        let play = IdlePlay::new(IdleKeys::read(0.0, 1.5, &[]), Some(1));
        let mut pi = PlayerIdles::default();
        let serial1 = pi.first.start_clip(fnv_game::idles::IdleSource::Script, clip.clone(), play);
        pi.first.cur.as_mut().unwrap().idle = 42;
        pi.first.cur.as_mut().unwrap().play.advance(0.75);
        let serial3 = pi.third.start_clip(fnv_game::idles::IdleSource::Script, clip, play);
        pi.third.cur.as_mut().unwrap().idle = 42;
        pi.third.cur.as_mut().unwrap().play.advance(0.6);

        world.insert_resource(PlayerBody::synthetic_script_models(third.clone(), Some(first.clone())));
        world.insert_resource(pi);
        world.insert_resource(AnimObjects {
            by_idle: HashMap::from([(42, vec![("PlayerItem".into(), "item.nif".into())])]),
            player_first: Some(PlayerHeld { rig_root: first.0, serial: serial1, entities: vec![first_root] }),
            player_third: Some(PlayerHeld { rig_root: third.0, serial: serial3, entities: vec![third_root] }),
            ..default()
        });
        world.run_system_once(hold).unwrap();
        assert!((world.get::<ModelPlaying>(first_root).unwrap().time - 0.75).abs() < 1e-5);
        assert!((world.get::<ModelPlaying>(third_root).unwrap().time - 0.6).abs() < 1e-5);

        // Ending both player idles despawns both ANIO trees.
        world.resource_mut::<PlayerIdles>().first.cur = None;
        world.resource_mut::<PlayerIdles>().third.cur = None;
        world.run_system_once(hold).unwrap();
        assert!(world.get_entity(first_root).is_err());
        assert!(world.get_entity(third_root).is_err());
    }
}
