//! PERF-009. Real material and mesh pairs for the player, streaming world
//! and explicitly configured Vigor camera. No GPU waits or visibility edits.
use super::*;
use crate::prepass::prepass_material_key;
use bevy_core_pipeline::prepass::DeferredPrepass;

type Pair = (AssetId<Mesh>, UntypedAssetId);
type Id = CachedRenderPipelineId;

#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
pub struct NvfLegacyMaterialPrewarm {
    pub view: Option<MainEntity>,
    pub pairs: Vec<Pair>,
    pub creator: Vec<Pair>,
    /// Actual player/prop entities. Used only for the first-specialization audit.
    pub observed: Vec<(MainEntity, bool)>,
    pub trace: bool,
}

impl NvfLegacyMaterialPrewarm {
    pub const MAX_PAIRS: usize = 8;
    pub const MAX_CREATOR: usize = 16;
}

#[derive(SystemParam)]
pub(super) struct NvfPrewarmParams<'w, 's> {
    request: Option<Res<'w, NvfLegacyMaterialPrewarm>>,
    rig: Option<Res<'w, NvfLegacyRigPrewarm>>,
    area: Option<Res<'w, NvfLegacyAreaPrewarm>>,
    ranges: Res<'w, RenderVisibilityRanges>,
    rigs: Query<
        'w,
        's,
        (
            &'static ExtractedView,
            &'static bevy_core_pipeline::prepass::NvfLegacyView,
        ),
    >,
    meshes: Res<'w, RenderAssets<RenderMesh>>,
    materials: Res<'w, ErasedRenderAssets<PreparedMaterial>>,
    views: Query<'w, 's, (&'static ExtractedView, &'static Msaa, Has<DeferredPrepass>)>,
    view_keys: Res<'w, ViewKeyCache>,
    prepass: Option<Res<'w, ViewKeyPrepassCache>>,
}

const MAX_KEYS: usize = 72;
#[derive(Resource, Default)]
pub(super) struct NvfWarmState {
    complete: Option<(MeshPipelineKey, Option<MeshPipelineKey>, bool)>,
    seen: HashSet<(bool, ErasedMaterialPipelineKey, MeshVertexBufferLayoutRef)>,
    main: HashSet<Id>,
    depth: HashSet<Id>,
    pending: Vec<Id>,
    display: HashSet<Id>,
    observed: HashSet<(MainEntity, bool)>,
    // First actual specialization per entity/pass: seen, matching ID, already ready.
    hits: [[usize; 3]; 4],
    last: Option<([usize; 6], [[usize; 3]; 4])>,
    reports: usize,
}

impl NvfWarmState {
    fn observe(
        &mut self,
        world: &World,
        view: RetainedViewEntity,
        request: &NvfLegacyMaterialPrewarm,
    ) {
        if self.reports >= 40 { return; }
        let main = world
            .resource::<SpecializedMaterialPipelineCache>()
            .get(&view);
        let depth = world
            .get_resource::<SpecializedPrepassMaterialPipelineCache>()
            .and_then(|c| c.get(&view));
        let cache = world.resource::<PipelineCache>();
        for &(entity, creator) in &request.observed {
            if self.observed.len() >= 2 * MAX_KEYS {
                break;
            }
            for (pass, id, warmed) in [
                (0, main.and_then(|m| m.get(&entity).copied()), &self.main),
                (
                    1,
                    depth.and_then(|m| m.get(&entity).map(|d| d.1)),
                    &self.depth,
                ),
            ] {
                let Some(id) = id else { continue };
                if !self.observed.insert((entity, pass == 1)) {
                    continue;
                }
                let row = &mut self.hits[2 * usize::from(creator) + pass];
                row[0] += 1;
                if warmed.contains(&id) {
                    row[1] += 1;
                    row[2] += usize::from(cache.get_render_pipeline(id).is_some());
                }
            }
        }
        if self.reports >= 16 && self.last.is_some_and(|(_, h)| h == self.hits) {
            return;
        }
        let mut stats = [
            self.main.len(),
            self.depth.len(),
            self.display.len(),
            0,
            0,
            0,
        ];
        for &id in self.main.iter().chain(&self.depth).chain(&self.display) {
            match cache.get_render_pipeline_state(id) {
                CachedPipelineState::Ok(_) => stats[3] += 1,
                CachedPipelineState::Err(_) => stats[5] += 1,
                _ => stats[4] += 1,
            }
        }
        if self.last != Some((stats, self.hits)) {
            self.last = Some((stats, self.hits));
            self.reports += 1;
            tracing::info!(
                "PERF-009 prewarm main/depth/display/ready/pending/error={stats:?} first[mirror main,depth,creator main,depth](seen/id_match/ready)={:?}",
                self.hits
            );
        }
    }
}

pub(super) fn nvf_prewarm_materials(world: &mut World, state: &mut SystemState<NvfPrewarmParams>) {
    world.resource_scope(|world, mut warm: Mut<NvfWarmState>| {
        let mut work = Vec::new();
        let active;
        {
            let p = state.get_mut(world).unwrap();
            let Some(request) = p.request else { return };
            let Some(camera) = request.view else {
                if request.pairs.is_empty() && request.creator.is_empty() && !warm.seen.is_empty() {
                    *warm = NvfWarmState::default();
                }
                return;
            };
            let Some((view, msaa, deferred)) = p.views.iter().find(|(view, _, _)| {
                let id = view.retained_view_entity;
                id.main_entity == camera && id.auxiliary_entity.is_none()
            }) else {
                return;
            };
            let view = view.retained_view_entity;
            active = view;
            let Some(&view_key) = p.view_keys.get(&view) else {
                return;
            };
            let pre = p
                .prepass
                .as_ref()
                .and_then(|p| p.get(&view))
                .copied()
                .filter(|v| {
                    deferred
                        || v.intersects(
                            MeshPipelineKey::DEPTH_PREPASS
                                | MeshPipelineKey::NORMAL_PREPASS
                                | MeshPipelineKey::MOTION_VECTOR_PREPASS,
                        )
                });
            let signature = (view_key, pre, deferred);
            if request.is_changed() || warm.complete != Some(signature) {
                let mut complete = true;
                // Mirror first. Bound both the speculative queue and per-frame creation.
                'pairs: for &(mesh_id, material_id) in request
                    .pairs
                    .iter()
                    .take(NvfLegacyMaterialPrewarm::MAX_PAIRS)
                    .chain(
                        request
                            .creator
                            .iter()
                            .take(NvfLegacyMaterialPrewarm::MAX_CREATOR),
                    )
                {
                    if warm.seen.len() >= MAX_KEYS {
                        break;
                    }
                    let (Some(mesh), Some(mat)) =
                        (p.meshes.get(mesh_id), p.materials.get(material_id))
                    else {
                        complete = false;
                        continue;
                    };
                    let props = &mat.properties;
                    let bits = MeshPipelineKey::from_bits_retain(mesh.key_bits.bits());
                    let main = main_material_key(view_key, mesh, props);
                    let depth =
                        pre.and_then(|v| prepass_material_key(v, bits, props, msaa, deferred));
                    for (is_depth, key) in [(false, Some(main)), (true, depth)] {
                        let Some(key) = key else { continue };
                        let mut history = MeshPipelineKey::empty();
                        if key.contains(MeshPipelineKey::MOTION_VECTOR_PREPASS) {
                            if mesh.layout.0.contains(Mesh::ATTRIBUTE_JOINT_INDEX)
                                && mesh.layout.0.contains(Mesh::ATTRIBUTE_JOINT_WEIGHT)
                            {
                                history |= MeshPipelineKey::HAS_PREVIOUS_SKIN;
                            }
                            if key.contains(MeshPipelineKey::MORPH_TARGETS) {
                                history |= MeshPipelineKey::HAS_PREVIOUS_MORPH;
                            }
                        }
                        for mesh_key in [Some(key), (!history.is_empty()).then_some(key | history)]
                            .into_iter()
                            .flatten()
                        {
                            let erased = ErasedMaterialPipelineKey {
                                type_id: material_id.type_id(),
                                mesh_key: ErasedMeshPipelineKey::new(mesh_key),
                                material_key: props.material_key.clone(),
                            };
                            if warm
                                .seen
                                .insert((is_depth, erased.clone(), mesh.layout.clone()))
                            {
                                work.push((is_depth, erased, mesh.layout.clone(), props.clone()));
                                if work.len() == 2 || warm.seen.len() >= MAX_KEYS {
                                    complete = false;
                                    break 'pairs;
                                }
                            }
                        }
                    }
                }
                warm.complete = complete.then_some(signature);
            }
        }
        // Check real IDs *before* adding this frame's requests, so a late hit
        // in Bevy's cache cannot masquerade as a successful advance warmup.
        if let Some(request) = world
            .get_resource::<NvfLegacyMaterialPrewarm>()
            .filter(|r| r.trace)
        {
            warm.observe(world, active, request);
        }
        // Queued descriptors are published by PipelineCache on a later frame.
        let cache = world.resource::<PipelineCache>();
        if let Some(pos) = warm
            .pending
            .iter()
            .position(|&id| cache.try_get_render_pipeline_descriptor(id).is_some())
        {
            let id = warm.pending.swap_remove(pos);
            if let Some(ids) = bevy_core_pipeline::core_3d::prewarm_legacy_display(world, id) {
                warm.display.extend(ids);
            }
        }
        for (depth, key, layout, props) in work {
            let result = if depth {
                let Some(specialize) = props.prepass_specialize else {
                    continue;
                };
                specialize(world, &key, &layout, &props)
            } else {
                let Some(specialize) = props.base_specialize else {
                    continue;
                };
                specialize(world, key, &layout, &props)
            };
            match result {
                Ok(id) if depth => {
                    warm.depth.insert(id);
                }
                Ok(id) => {
                    if warm.main.insert(id)
                        && matches!(props.render_phase_type, RenderPhaseType::Transparent)
                    {
                        warm.pending.push(id);
                    }
                }
                Err(err) => error!("Legacy material prewarm: {err}"),
            }
        }
    });
}

// Independent of the new-game/creator deadline. Keep IDs only, never pin a
// streamed cell or model. The real draw path always has priority over hints.
type Shape = (MainEntity, AssetId<Mesh>, UntypedAssetId);

#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
pub struct NvfLegacyAreaPrewarm {
    pub camera: Option<MainEntity>,
    pub shapes: Vec<Shape>,
    pub generation: u64,
}

#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
pub struct NvfLegacyRigPrewarm {
    pub shapes: Vec<Shape>,
}

#[derive(Resource, Default)]
pub(super) struct AreaState {
    rig: std::collections::VecDeque<(Shape, u8)>,
    stream: std::collections::VecDeque<(Shape, u8)>,
    generation: u64,
    started: bool,
    seen: HashSet<(bool, ErasedMaterialPipelineKey, MeshVertexBufferLayoutRef)>,
    display: std::collections::VecDeque<(Id, u8)>,
    rig_ids: HashSet<Id>,
    first: HashSet<MainEntity>,
    hits: [usize; 3],
    trace: bool,
    reports: u32,
    rig_sample_frames: u8,
    probes: std::collections::VecDeque<(MainEntity, bool, Id, u8)>,
    stream_hits: [[u32; 3]; 2],
    stream_reports: u32,
}

/// Contract of the isolated 3D menu camera, including the required components
/// installed by Core3d and NifMaterialPlugin. Image targets keep BGRA on GL.
fn rig_key() -> MeshPipelineKey {
    let mut key = MeshPipelineKey::from_msaa_samples(4)
        | MeshPipelineKey::from_target_format(TextureFormat::Bgra8UnormSrgb)
        | MeshPipelineKey::VIEW_PROJECTION_PERSPECTIVE
        | MeshPipelineKey::SHADOW_FILTER_METHOD_GAUSSIAN
        | MeshPipelineKey::TONEMAP_IN_SHADER
        | MeshPipelineKey::TONEMAP_METHOD_LINEAR
        | MeshPipelineKey::DEBAND_DITHER
        | MeshPipelineKey::VIEW_TRANSMISSION_TEXTURE
        | crate::ScreenSpaceTransmission::default()
            .quality
            .pipeline_key();
    if !std::env::var("NVF_LEGACY_RIG").is_ok_and(|v| v == "0")
        && !std::env::var("NVF_LEGACY_CLASSIC_LIGHT").is_ok_and(|v| v == "0")
    {
        key |= MeshPipelineKey::NVF_LEGACY_WORLD_LIT | MeshPipelineKey::NVF_LEGACY_LINEAR_RIG;
    }
    key
}

pub(super) fn nvf_prewarm_area(world: &mut World, state: &mut SystemState<NvfPrewarmParams>) {
    world.resource_scope(|world, mut area: Mut<AreaState>| area.prepare(world, state));
}

fn actual(world: &World, view: RetainedViewEntity, entity: MainEntity, depth: bool) -> Option<Id> {
    if depth {
        Some(
            world
                .get_resource::<SpecializedPrepassMaterialPipelineCache>()?
                .get(&view)?
                .get(&entity)?
                .1,
        )
    } else {
        world
            .resource::<SpecializedMaterialPipelineCache>()
            .get(&view)?
            .get(&entity)
            .copied()
    }
}

impl AreaState {
    fn prepare(&mut self, world: &mut World, state: &mut SystemState<NvfPrewarmParams>) {
        let mut work = Vec::new();
        {
            let p = state.get(world).unwrap();
            let (Some(rig), Some(area)) = (p.rig, p.area) else {
                return;
            };
            static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            self.trace = *TRACE
                .get_or_init(|| std::env::var("NVF_LEGACY_CREATOR_TRACE").is_ok_and(|v| v == "1"));
            if !self.started && !rig.shapes.is_empty() {
                self.started = true;
                self.rig
                    .extend(rig.shapes.iter().take(512).map(|s| (*s, 0)));
            }
            if self.generation != area.generation {
                self.generation = area.generation;
                for &shape in area.shapes.iter().take(256) {
                    if self.stream.len() >= 1024 {
                        self.stream.pop_front();
                    }
                    self.stream.push_back((shape, 0));
                }
            }
            // Some hidden parts never specialize. Bound observation in
            // actual Vigor frames, without spending it on an unrelated menu.
            if self.trace && self.first.len() < rig.shapes.len() && self.reports < 16
                && self.rig_sample_frames < 120
            {
                for (view, role) in p.rigs.iter() {
                    if *role != bevy_core_pipeline::prepass::NvfLegacyView::Vigor {
                        continue;
                    }
                    let id = view.retained_view_entity;
                    let Some(main) = world
                        .resource::<SpecializedMaterialPipelineCache>()
                        .get(&id)
                    else {
                        continue;
                    };
                    self.rig_sample_frames = self.rig_sample_frames.saturating_add(1);
                    let prior = self.first.len();
                    for &(entity, _, _) in &rig.shapes {
                        if self.first.contains(&entity) { continue; }
                        let Some(pipeline) = main.get(&entity) else {
                            continue;
                        };
                        if self.first.insert(entity) {
                            self.hits[0] += 1;
                            if self.rig_ids.contains(pipeline) {
                                self.hits[1] += 1;
                                self.hits[2] += usize::from(
                                    world
                                        .resource::<PipelineCache>()
                                        .get_render_pipeline(*pipeline)
                                        .is_some(),
                                );
                            }
                        }
                    }
                    if prior != self.first.len() {
                        self.reports += 1;
                        tracing::info!(
                            "PERF-009 Vigor first seen/id_match/ready={:?} view_match={} warm_ids={}",
                            self.hits,
                            p.view_keys.get(&id) == Some(&rig_key()),
                            self.rig_ids.len()
                        );
                    }
                }
            }
            if self.rig.is_empty() && self.stream.is_empty() && self.display.is_empty()
                && self.probes.is_empty()
            {
                return;
            }
            // This sample is restricted to *new* area keys that had no
            // live specialization when requested. A timeout is not a miss.
            if !self.probes.is_empty() {
                if let Some((view, _, _)) = p.views.iter().find(|(v, _, _)| {
                    let id = v.retained_view_entity;
                    Some(id.main_entity) == area.camera && id.auxiliary_entity.is_none()
                }) {
                    let prior = self.stream_hits;
                    self.probes.retain_mut(|(entity, depth, expected, age)| {
                        *age += 1;
                        let Some(id) = actual(world, view.retained_view_entity, *entity, *depth)
                        else {
                            return *age < 120;
                        };
                        let row = &mut self.stream_hits[usize::from(*depth)];
                        row[0] += 1;
                        if id == *expected {
                            row[1] += 1;
                            row[2] += u32::from(
                                world
                                    .resource::<PipelineCache>()
                                    .get_render_pipeline(id)
                                    .is_some(),
                            );
                        }
                        false
                    });
                    if self.stream_hits != prior && self.stream_reports < 32 {
                        self.stream_reports += 1;
                        tracing::info!(
                            "PERF-009 area sample main/depth seen/id_match/ready={:?}",
                            self.stream_hits
                        );
                    }
                }
            }
            // At most two new keys, 64 inspections and one alternate per
            // frame. Rotate missing uploads instead of blocking the queue.
            for interface in [true, false] {
                let queue = if interface {
                    &mut self.rig
                } else {
                    &mut self.stream
                };
                if queue.is_empty() || work.len() >= 2 {
                    continue;
                }
                let (view_key, pre, deferred, retained) = if interface {
                    (rig_key(), None, false, None)
                } else {
                    let Some((view, _, deferred)) = p.views.iter().find(|(v, _, _)| {
                        let id = v.retained_view_entity;
                        Some(id.main_entity) == area.camera && id.auxiliary_entity.is_none()
                    }) else {
                        continue;
                    };
                    let id = view.retained_view_entity;
                    let Some(&key) = p.view_keys.get(&id) else {
                        continue;
                    };
                    let pre = p
                        .prepass
                        .as_ref()
                        .and_then(|c| c.get(&id))
                        .copied()
                        .filter(|k| {
                            deferred
                                || k.intersects(
                                    MeshPipelineKey::DEPTH_PREPASS
                                        | MeshPipelineKey::NORMAL_PREPASS
                                        | MeshPipelineKey::MOTION_VECTOR_PREPASS,
                                )
                        });
                    (key, pre, deferred, Some(id))
                };
                for _ in 0..queue.len().min(32) {
                    let Some((shape, retry)) = queue.pop_front() else {
                        break;
                    };
                    let (entity, mesh_id, material_id) = shape;
                    let (Some(mesh), Some(mat)) =
                        (p.meshes.get(mesh_id), p.materials.get(material_id))
                    else {
                        if retry < 16 {
                            queue.push_back((shape, retry + 1));
                        }
                        continue;
                    };
                    let props = &mat.properties;
                    let bits = MeshPipelineKey::from_bits_retain(mesh.key_bits.bits());
                    let main = main_material_key(view_key, mesh, props);
                    let depth = pre.and_then(|k| {
                        prepass_material_key(
                            k,
                            bits,
                            props,
                            &Msaa::from_samples(view_key.msaa_samples()),
                            deferred,
                        )
                    });
                    for (is_depth, key) in [(false, Some(main)), (true, depth)] {
                        let Some(key) = key else { continue };
                        let mut key = key;
                        if p.ranges.entity_has_crossfading_visibility_ranges(entity) {
                            key |= MeshPipelineKey::VISIBILITY_RANGE_DITHER;
                        }
                        if work.len() == 2 {
                            queue.push_front((shape, retry));
                            break;
                        }
                        let erased = ErasedMaterialPipelineKey {
                            type_id: material_id.type_id(),
                            mesh_key: ErasedMeshPipelineKey::new(key),
                            material_key: props.material_key.clone(),
                        };
                        if self.seen.len() >= 512 {
                            self.seen.clear();
                        }
                        if self
                            .seen
                            .insert((is_depth, erased.clone(), mesh.layout.clone()))
                        {
                            let probe = self.trace
                                && self.stream_reports < 32
                                && retained
                                    .is_some_and(|v| actual(world, v, entity, is_depth).is_none());
                            work.push((
                                interface,
                                probe.then_some(entity),
                                is_depth,
                                erased,
                                mesh.layout.clone(),
                                props.clone(),
                            ));
                        }
                    }
                    if work.len() == 2 {
                        break;
                    }
                }
            }
        }
        if let Some((id, retry)) = self.display.pop_front() {
            if world
                .resource::<PipelineCache>()
                .try_get_render_pipeline_descriptor(id)
                .is_some()
            {
                let _ = bevy_core_pipeline::core_3d::prewarm_legacy_display(world, id);
            } else if retry < 8 {
                self.display.push_back((id, retry + 1));
            }
        }
        for (interface, probe, depth, key, layout, props) in work {
            let result = if depth {
                let Some(f) = props.prepass_specialize else {
                    continue;
                };
                f(world, &key, &layout, &props)
            } else {
                let Some(f) = props.base_specialize else {
                    continue;
                };
                f(world, key, &layout, &props)
            };
            if let (Some(entity), Ok(id)) = (probe, &result) {
                if self.probes.len() < 64 {
                    self.probes.push_back((entity, depth, *id, 0));
                }
            }
            match result {
                Ok(id) if interface => {
                    self.rig_ids.insert(id);
                }
                Ok(id)
                    if !depth
                        && matches!(props.render_phase_type, RenderPhaseType::Transparent)
                        && self.display.len() < 64 =>
                {
                    self.display.push_back((id, 0))
                }
                Ok(_) => {}
                Err(err) => error!("Legacy area prewarm: {err}"),
            }
        }
    }
}

#[cfg(test)]
mod area_tests {
    use super::*;
    #[test]
    fn interface_has_no_world_depth_and_keeps_image_msaa() {
        let key = rig_key();
        assert_eq!(key.msaa_samples(), 4);
        assert_eq!(key.target_format(), TextureFormat::Bgra8UnormSrgb);
        assert!(!key.intersects(MeshPipelineKey::ALL_PREPASS_BITS));
        assert!(
            key.contains(
                MeshPipelineKey::VIEW_TRANSMISSION_TEXTURE | MeshPipelineKey::DEBAND_DITHER
            )
        );
    }
}
