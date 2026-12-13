//! PERF-009. Only real assets of the prop and player, for the current player
//! view. No hidden draws, guessed view formats, GPU waits or visibility edits.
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
        if self.reports >= 40
            || (self.reports >= 16 && self.last.is_some_and(|(_, h)| h == self.hits))
        {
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
