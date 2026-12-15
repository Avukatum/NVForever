//! E021 LR-003. Keep a single display-encoded attachment across consecutive
//! eligible batches. The next linear consumer always sees the native view.
//! The E020 FP16 / gamma 2.2 path is retained for same-binary comparison.
#[path = "legacy_display_plan.rs"]
mod plan;
use self::plan::{Counts, Mode, batches};
use crate::{
    blit::{BlitPipeline, BlitPipelineKey},
    core_3d::{CORE_3D_DEPTH_FORMAT, Transparent3d},
};
use bevy_diagnostic::FrameCount;
use bevy_ecs::prelude::*;
use bevy_render::{
    diagnostic::RecordDiagnostics,
    render_phase::{DrawFunctions, SortedRenderPhase},
    render_resource::*,
    renderer::{RenderAdapter, RenderContext},
    view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
};
use bevy_shader::ShaderDefVal;
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

type Id = CachedRenderPipelineId;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Path {
    Compact,
    Float,
}

fn path(format: TextureFormat) -> Option<Path> {
    static SETTING: OnceLock<Option<Path>> = OnceLock::new();
    let setting = (*SETTING.get_or_init(|| {
        if !std::env::var("NVF_RENDERER").is_ok_and(|v| v == "legacy") {
            return None;
        }
        match std::env::var("NVF_LEGACY_HW_BLEND").as_deref() {
            Ok("0") => None,
            Ok("e020") => Some(Path::Float),
            _ => Some(Path::Compact),
        }
    }))?;
    match format {
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Bgra8UnormSrgb => Some(setting),
        // Plain linear UNORM8 cannot survive the same UNORM8 round trip.
        TextureFormat::Rgba8Unorm | TextureFormat::Bgra8Unorm => Some(Path::Float),
        _ => None,
    }
}

impl Path {
    fn format(self) -> TextureFormat {
        match self {
            Path::Compact => TextureFormat::Rgba8Unorm,
            Path::Float => TextureFormat::Rgba16Float,
        }
    }
}

// One descriptor cache per render device, also available before the first draw.
// The lock protects only descriptor registration and lookup, never GPU work.
#[derive(Resource, Default)]
pub(crate) struct DisplayPipelines(Mutex<Variants>);

#[derive(Default)]
struct Variants {
    alternates: HashMap<Id, Option<(Mode, Id)>>,
    conversions: HashMap<TextureFormat, (Id, Id)>,
}

struct DisplayTarget {
    texture: Texture,
    view: TextureView,
    decode: BindGroup,
    encode: Option<(TextureViewId, BindGroup)>,
}

/// Local scratch reused across frames. No global mutable view or phase state.
#[derive(Default)]
pub struct DisplayBlendCache {
    display: Option<DisplayTarget>,
    draws: Vec<(usize, Mode, Id)>,
}

fn has(f: &FragmentState, def: &'static str) -> bool {
    f.shader_defs.contains(&ShaderDefVal::from(def))
}

fn classify(f: &FragmentState) -> Option<(Mode, &'static str)> {
    if has(f, "NVF_LEGACY_PREMUL_LIT") { return None; }
    let source = has(f, "NVF_LEGACY_STATIC_UNLIT") || has(f, "NVF_LEGACY_WORLD_LIT");
    if has(f, "NVF_LEGACY_HW_ADD_ELIGIBLE") && source {
        Some((Mode::Add, "NVF_LEGACY_HW_DISPLAY_ADD"))
    } else if has(f, "NVF_LEGACY_HW_ALPHA_ELIGIBLE") && source {
        Some((Mode::Alpha, "NVF_LEGACY_HW_DISPLAY_ALPHA"))
    } else if has(f, "NVF_LEGACY_HW_MULTIPLY_ELIGIBLE") && has(f, "BLEND_MULTIPLY") {
        Some((Mode::Multiply, "NVF_LEGACY_HW_DISPLAY_MULTIPLY"))
    } else {
        None
    }
}

impl Variants {
    fn alternate(&mut self, cache: &PipelineCache, id: Id) -> Option<(Mode, Id)> {
        if let Some(result) = self.alternates.get(&id) {
            return *result;
        }
        // A newly queued descriptor may not be visible until process_queue.
        // Never memoize this transient miss as an ineligible material.
        let original = cache.try_get_render_pipeline_descriptor(id)?;
        *self.alternates.entry(id).or_insert_with(|| {
            let fragment = original.fragment.as_ref()?;
            if original.multisample.count != 1 || fragment.targets.len() != 1 {
                return None;
            }
            let (mode, def) = classify(fragment)?;
            let target = fragment.targets[0].as_ref()?;
            let blend = target.blend?;
            let path = path(target.format)?;
            let lit = has(fragment, "NVF_LEGACY_WORLD_LIT");
            if lit && path != Path::Compact { return None; }
            let mut d = original.clone();
            let f = d.fragment.as_mut()?;
            let t = f.targets[0].as_mut()?;
            t.format = path.format();
            if mode == Mode::Add {
                t.blend = Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Add,
                    },
                    alpha: blend.alpha,
                });
            }
            f.shader_defs.push(def.into());
            if path == Path::Compact {
                if ["NVF_SOFT_FADE", "SOFT_EDGES", "PREPASS_COVERAGE", "MESH_TERRAIN_BLEND",
                    "MESHLET_MESH_MATERIAL_PASS", "NVF_PBR_VIEW", "NVF_RTGI_VOLUME",
                    "FIRST_PERSON_DEPTH", "NVF_PHYSICAL_PBR"].iter().any(|name| has(f, name)) {
                    return None;
                }
                f.shader_defs.push((if lit { "NVF_LEGACY_DISPLAY_LIT" } else { "NVF_LEGACY_DISPLAY_COMPACT" }).into());
            }
            d.label = Some(format!("legacy-display-{def}").into());
            Some((mode, cache.queue_render_pipeline(d)))
        })
    }

    fn conversions(
        &mut self,
        cache: &PipelineCache,
        blit: &BlitPipeline,
        format: TextureFormat,
        path: Path,
    ) -> (Id, Id) {
        *self.conversions.entry(format).or_insert_with(|| {
            let conversion = |encode| {
                let mut d = blit.specialize(BlitPipelineKey {
                    target_format: if encode { path.format() } else { format },
                    blend_state: None,
                    samples: 1,
                    source_space: None,
                    hdr: false,
                    hdr_gamma22: false,
                });
                let def = match (path, encode) {
                    (Path::Compact, true) => "NVF_LEGACY_SDR_ENCODE",
                    (Path::Compact, false) => "NVF_LEGACY_SDR_DECODE",
                    (Path::Float, true) => "NVF_LEGACY_DISPLAY_ENCODE",
                    (Path::Float, false) => "NVF_LEGACY_DISPLAY_DECODE",
                };
                if path == Path::Compact {
                    // A conversion and its following geometry share the pass.
                    // The fullscreen triangle must neither test nor write depth.
                    d.depth_stencil = Some(DepthStencilState {
                        format: CORE_3D_DEPTH_FORMAT,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(CompareFunction::Always),
                        stencil: Default::default(),
                        bias: Default::default(),
                    });
                }
                d.fragment.as_mut().unwrap().shader_defs.push(def.into());
                d.label = Some(def.into());
                cache.queue_render_pipeline(d)
            };
            (conversion(true), conversion(false))
        })
    }
}

/// Queue exactly the alternate and conversion descriptors used on the first
/// real transparent draw. Never wait for either compilation or submission.
pub fn prewarm_legacy_display(world: &World, id: Id) -> Option<[Id; 3]> {
    let cache = world.get_resource::<PipelineCache>()?;
    let blit = world.get_resource::<BlitPipeline>()?;
    let descriptor = cache.try_get_render_pipeline_descriptor(id)?;
    let format = descriptor.fragment.as_ref()?.targets.first()?.as_ref()?.format;
    let path = path(format)?;
    if !supported(world, path) {
        return None;
    }
    let mut variants = world.get_resource::<DisplayPipelines>()?.0.lock().ok()?;
    let (_, alternate) = variants.alternate(cache, id)?;
    let (encode, decode) = variants.conversions(cache, blit, format, path);
    Some([alternate, encode, decode])
}

fn supported(world: &World, path: Path) -> bool {
    let features = world
        .resource::<RenderAdapter>()
        .get_texture_format_features(path.format());
    features.flags.contains(TextureFormatFeatureFlags::BLENDABLE)
        && features
            .allowed_usages
            .contains(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING)
}

fn diagnostics_on() -> bool {
    static TRACE: OnceLock<bool> = OnceLock::new();
    *TRACE.get_or_init(|| {
        std::env::var("NVF_LEGACY_GPU_PASSES").is_ok_and(|v| v == "1")
            || std::env::var_os("NVF_PLAY_TEST_PIPELINE_LOG").is_some()
    })
}

/// LR-003. Called only for an SDR, non-OIT, full-view camera with just
/// the degenerate anchor after the before-copy prefix. Never speculate about
/// arbitrary custom materials, cold Add, or a pipeline still being queued.
/// Cache states are immutable between these two render graph nodes.
pub fn legacy_snapshot_unused(
    world: &World,
    target: &ViewTarget,
    phase: &SortedRenderPhase<Transparent3d>,
) -> bool {
    let format = target.main_texture_format();
    if path(format) != Some(Path::Compact) || target.sampled_main_texture().is_some() {
        return false;
    }
    if phase.items.is_empty() {
        return true;
    }
    if !supported(world, Path::Compact) || !world.contains_resource::<BlitPipeline>() {
        return false;
    }
    let Ok(variants) = world.resource::<DisplayPipelines>().0.lock() else { return false };
    let conversions = variants.conversions.get(&format);
    let cache = world.resource::<PipelineCache>();
    let ready = |id| cache.get_render_pipeline(id).is_some();
    let can_convert = conversions.is_some_and(|&(encode, decode)| ready(encode) && ready(decode));
    batches(phase.items.len(), |i| {
        phase.items.get_index(i).unwrap().1.batch_range.len()
    }).all(|i| {
        let id = phase.items.get_index(i).unwrap().1.pipeline;
        // Straight-alpha NIFs never sample the snapshot on *either* branch.
        // Add still needs a ready hardware alternate, or a previous frame's
        // missing conversion could send it down the sampling reference path.
        (can_convert && matches!(variants.alternates.get(&id), Some(Some((_, alt))) if ready(*alt)))
            || cache.try_get_render_pipeline_descriptor(id).and_then(|d| d.fragment.as_ref())
                .is_some_and(|f| matches!(classify(f), Some((Mode::Alpha, _))))
    })
}

pub(super) fn render(
    state: &mut DisplayBlendCache,
    world: &World,
    ctx: &mut RenderContext<'_, '_>,
    view: Entity,
    target: &ViewTarget,
    depth: &ViewDepthStencilTexture,
    phase: &SortedRenderPhase<Transparent3d>,
) -> bool {
    let format = target.main_texture_format();
    let Some(path) = path(format) else {
        return false;
    };
    if target.sampled_main_texture().is_some() || !supported(world, path) {
        return false;
    }
    let Some(blit) = world.get_resource::<BlitPipeline>() else {
        return false;
    };
    let cache = world.resource::<PipelineCache>();
    let compact = path == Path::Compact;
    let draws = &mut state.draws;
    draws.clear();
    let mut counts = Counts::default();
    let mut reasons = [0usize; 7];
    let mut lit_hw = 0usize;
    let frame = world.get_resource::<FrameCount>().map_or(0, |f| f.0 as usize);
    let sample = diagnostics_on() && frame % 120 == 1;
    let (encode, decode) = {
        let Ok(mut variants) = world.resource::<DisplayPipelines>().0.lock() else {
            return false;
        };
        for index in batches(phase.items.len(), |i| {
            phase.items.get_index(i).unwrap().1.batch_range.len()
        }) {
            let item = phase.items.get_index(index).unwrap().1;
            let (mode, id) = match variants.alternate(cache, item.pipeline) {
                Some(v) if cache.get_render_pipeline(v.1).is_some() => v,
                fallback => {
                    counts.pending += usize::from(fallback.is_some());
                    (Mode::Linear, item.pipeline)
                }
            };
            if sample {
                let d = cache.try_get_render_pipeline_descriptor(item.pipeline);
                let f = d.and_then(|d| d.fragment.as_ref());
                if mode != Mode::Linear {
                    lit_hw += usize::from(f.is_some_and(|f| has(f, "NVF_LEGACY_WORLD_LIT")));
                } else {
                    let reason = match f {
                        None => 0,
                        Some(f) if has(f, "REFRACT") || has(f, "NVF_SOFT_FADE") || has(f, "FIRST_PERSON_DEPTH") => 1,
                        Some(f) if classify(f).is_some() => 2,
                        _ => match d.and_then(|d| d.label.as_deref()).and_then(|l| l.rsplit_once(" legacy-lit-reference:")) {
                            Some((_, "view")) => 3,
                            Some((_, "base-material")) => 4,
                            Some(_) => 5,
                            None => 6,
                        },
                    };
                    reasons[reason] += 1;
                }
            }
            counts.push(mode, compact);
            draws.push((index, mode, id));
        }
        if counts.pairs == 0 {
            if sample {
                bevy_log::info!(
                    "LR-003 frame={frame} view={view:?} reference={} cold={} conversions=0 fallback[descriptor,special,variant,view,base,surface_or_settings,other]={reasons:?}",
                    counts.reference,
                    counts.pending
                );
            }
            return false;
        }
        variants.conversions(cache, blit, format, path)
    };
    let (Some(encode), Some(decode)) = (
        cache.get_render_pipeline(encode),
        cache.get_render_pipeline(decode),
    ) else {
        if sample {
            bevy_log::info!(
                "LR-003 frame={frame} view={view:?} reference={} pending_conversion=true",
                draws.len()
            );
        }
        return false;
    };
    let size = target.main_texture().size();
    if state
        .display
        .as_ref()
        .is_none_or(|d| d.texture.size() != size || d.texture.format() != path.format())
    {
        let texture = ctx.render_device().create_texture(&TextureDescriptor {
            label: Some("legacy-display-transparent-target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: path.format(),
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&TextureViewDescriptor::default());
        let decode = blit.create_bind_group(ctx.render_device(), &view, cache);
        state.display = Some(DisplayTarget {
            texture,
            view,
            decode,
            encode: None,
        });
    }
    let display = state.display.as_mut().unwrap();
    let source = target.main_texture_view();
    if display.encode.as_ref().is_none_or(|(id, _)| *id != source.id()) {
        display.encode = Some((
            source.id(),
            blit.create_bind_group(ctx.render_device(), source, cache),
        ));
    }
    let encode_bind = &display.encode.as_ref().unwrap().1;
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    // PERF-008: compact rendering bypasses the regular phase's detailed
    // windows. Sample actual sorted draws under the existing timer budget.
    static DETAIL: OnceLock<bool> = OnceLock::new();
    let detail = diagnostics.is_some()
        && *DETAIL.get_or_init(|| {
            std::env::var("NVF_LEGACY_GPU_PASSES").is_ok_and(|v| v == "1")
                && std::env::var("NVF_LEGACY_TRANSPARENT_DETAIL").is_ok_and(|v| v == "1")
                && !std::env::var("NVF_PLAY_TEST_PROFILE_STATS").is_ok_and(|v| v.trim() == "1")
        })
        && world.resource::<bevy_render::renderer::RenderDevice>().features()
            .contains(WgpuFeatures::TIMESTAMP_QUERY_INSIDE_PASSES);
    let sampled_view = if detail {
        world.get::<ExtractedView>(view).map(|v| v.retained_view_entity.main_entity.id())
    } else { None };
    let picks = sampled_view.map(|_| plan::sampled_groups(frame, draws.len(), |i| {
        let (index, mode, id) = draws[i];
        let item = phase.items.get_index(index).unwrap().1;
        (mode, id, item.draw_function)
    }));
    let total = diagnostics.time_span(ctx.command_encoder(), "main_transparent_pass_3d");
    let draw_functions = world.resource::<DrawFunctions<Transparent3d>>();
    let mut draw_functions = draw_functions.write();
    draw_functions.prepare(world);

    let mut coverage = bevy_render::render_phase::LegacyDrawCoverage::sample_frame(frame as u32)
        .then(Box::<bevy_render::render_phase::LegacyDrawCoverage>::default);
    let mut start = 0;
    let mut pair = 0;
    // End the phase in native space, even if the last run was hardware.
    while start < draws.len() || (compact && start == draws.len() && draws[start - 1].1 != Mode::Linear) {
        let mode = draws.get(start).map_or(Mode::Linear, |d| d.1);
        let end = start
            + draws[start..]
                .iter()
                .take_while(|d| d.1.can_follow(mode, compact))
                .count();
        let hardware = mode != Mode::Linear;
        let (enc_label, dec_label) = if diagnostics_on() {
            counts.timing(pair, frame, detail).unzip()
        } else {
            (None, None)
        };
        let destination = if hardware { &display.view } else { source };
        let clear = |view| RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Default::default()),
                store: StoreOp::Store,
            },
        };
        // E020 control keeps separate conversion passes and its FP16 boundaries.
        let standalone =
            |ctx: &mut RenderContext<'_, '_>, encode_input: bool, label: Option<&'static str>| {
                let (pipeline, bind, output) = if encode_input {
                    (encode, encode_bind, &display.view)
                } else {
                    (decode, &display.decode, source)
                };
                let recorder = label.and(diagnostics);
                let span = recorder.time_span(ctx.command_encoder(), label.unwrap_or_default());
                {
                    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
                        label,
                        color_attachments: &[Some(clear(output))],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_pipeline(pipeline);
                    pass.set_bind_group(0, bind, &[]);
                    pass.draw(0..3, 0..1);
                }
                span.end(ctx.command_encoder());
            };
        if !compact && hardware {
            standalone(ctx, true, enc_label);
        }
        let convert = compact && (hardware || start != 0);
        let attachment = if convert {
            clear(destination)
        } else if hardware {
            RenderPassColorAttachment {
                view: destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                },
            }
        } else {
            target.get_color_attachment()
        };
        {
            let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some(if hardware {
                    "legacy_display_hardware"
                } else {
                    "legacy_display_reference"
                }),
                color_attachments: &[Some(attachment)],
                depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if convert {
                let (pipeline, bind, label) = if hardware {
                    (encode, encode_bind, enc_label)
                } else {
                    (decode, &display.decode, dec_label)
                };
                let recorder = label.and(diagnostics);
                let span = recorder.pass_span(&mut pass, label.unwrap_or_default());
                pass.set_render_pipeline(pipeline);
                pass.set_bind_group(0, bind, &[]);
                pass.draw(0..3, 0..1);
                span.end(&mut pass);
            }
            if let Some(c) = coverage.take() { pass.resume_legacy_coverage(c); }
            let mut active = None;
            for (offset, &(index, actual_mode, id)) in draws[start..end].iter().enumerate() {
                let (_, item) = phase.items.get_index(index).unwrap();
                let selected = Transparent3d {
                    sorting_info: item.sorting_info,
                    distance: item.distance,
                    pipeline: id,
                    entity: item.entity,
                    draw_function: item.draw_function,
                    batch_range: item.batch_range.clone(),
                    extra_index: item.extra_index.clone(),
                    indexed: item.indexed,
                };
                let at = start + offset;
                if let Some(group) = picks.as_ref().and_then(|p| p.iter().find(|r| r.start == at)) {
                    // Identical mode, pipeline and draw function imply the same
                    // render pass. Never bracket a conversion or a cold pipeline.
                    debug_assert!(group.end <= end);
                    let camera = sampled_view.unwrap();
                    let instances: usize = draws[group.clone()].iter()
                        .map(|&(i, _, _)| phase.items.get_index(i).unwrap().1.batch_range.len()).sum();
                    let descriptor = cache.try_get_render_pipeline_descriptor(id);
                    let family = match descriptor.and_then(|d| d.fragment.as_ref()) {
                        Some(f) if has(f, "NVF_LEGACY_WORLD_LIT") => "lit",
                        Some(f) if has(f, "NVF_LEGACY_STATIC_UNLIT") => "unlit",
                        Some(f) if has(f, "BLEND_MULTIPLY") => "multiply",
                        _ => "other",
                    };
                    let write = descriptor.and_then(|d| d.depth_stencil.as_ref()).and_then(|d| d.depth_write_enabled);
                    if cache.get_render_pipeline(id).is_some() {
                        let surface = descriptor.and_then(|d| d.label.as_deref()).unwrap_or("unknown").replace('/', "_");
                        let span = diagnostics.time_span(&mut pass, format!(
                            "legacy-batch calls={} instances={instances} main_bits={} view_bits={} mode={actual_mode:?} family={family} role={} surface={surface} depth_write={write:?} pipeline={id:?} batches={}..{}-of-{}",
                            group.len(), item.entity.1.id().to_bits(), camera.to_bits(),
                            crate::prepass::legacy_role(world, view), at, group.end, draws.len(),
                        ));
                        active = Some((group.end, span));
                    }
                }
                if let Err(err) = draw_functions
                    .get_mut(item.draw_function)
                    .unwrap()
                    .draw(world, &mut pass, view, &selected)
                {
                    bevy_log::error!("Legacy display transparent draw: {err:?}");
                }
                if active.as_ref().is_some_and(|(stop, _)| *stop == at + 1) {
                    active.take().unwrap().1.end(&mut pass);
                }
            }
            coverage = pass.finish_legacy_coverage();
        }
        if !compact && hardware {
            standalone(ctx, false, dec_label);
        }
        if (compact && convert && !hardware) || (!compact && hardware) {
            pair += 1;
        }
        if start == draws.len() {
            break;
        }
        start = end;
    }
    total.end(ctx.command_encoder());
    if let Some(c) = coverage {
        super::report_coverage(world, view, frame as u32, if compact { "compact+linear" } else { "float+linear" }, &c);
    }
    if sample {
        bevy_log::info!(
            "LR-003 frame={frame} view={view:?} path={path:?} batches={} hw={} add={} alpha={} multiply={} reference={} cold={} conversions={} target_switches={} render_passes={} e020_pairs_same_order={} lit_hw={lit_hw} fallback[descriptor,special,variant,view,base,surface_or_settings,other]={reasons:?}",
            draws.len(),
            draws.len() - counts.reference,
            counts.add,
            counts.alpha,
            counts.multiply,
            counts.reference,
            counts.pending,
            pair * 2,
            pair * 2,
            counts.passes(compact),
            counts.e020_pairs
        );
    }
    true
}
