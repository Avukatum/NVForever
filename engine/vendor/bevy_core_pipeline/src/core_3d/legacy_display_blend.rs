//! E020 LR-003: actual-destination hardware display blending for ordinary
//! SDR transparent materials. No change to sort, depth, HDR, refraction or
//! post-processing ABI. Ineligible runs remain in the linear main target.
use std::collections::HashMap;
use bevy_ecs::prelude::*;
use bevy_render::{
    diagnostic::RecordDiagnostics,
    render_phase::{DrawFunctions, SortedRenderPhase},
    render_resource::*,
    renderer::{RenderAdapter, RenderContext},
    view::{ViewDepthStencilTexture, ViewTarget},
};
use bevy_shader::ShaderDefVal;
use crate::{blit::{BlitPipeline, BlitPipelineKey}, core_3d::Transparent3d};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode { Linear, Add, AlphaMultiply }

#[derive(Default)]
/// Persistent local state of the main transparent render system.
/// Fields remain private to the Legacy display blending implementation.
pub struct DisplayBlendCache {
    variants: HashMap<CachedRenderPipelineId, Option<(Mode, CachedRenderPipelineId)>>,
    conversions: HashMap<TextureFormat, (CachedRenderPipelineId, CachedRenderPipelineId)>,
    texture: Option<(Extent3d, Texture, TextureView)>,
    sample: u32,
}

fn has(f: &FragmentState, def: &'static str) -> bool {
    f.shader_defs.contains(&ShaderDefVal::from(def))
}

fn alternate(cache: &PipelineCache, state: &mut DisplayBlendCache, id: CachedRenderPipelineId) -> Option<(Mode, CachedRenderPipelineId)> {
    if let Some(&v) = state.variants.get(&id) { return v; }
    let descriptor = cache.try_get_render_pipeline_descriptor(id)?;
    let f = descriptor.fragment.as_ref()?;
    // The marker is emitted by NifSurface only after its real base-material
    // and extension keys are checked, not inferred from a generic blend state.
    let (mode, def) = if has(f, "NVF_LEGACY_HW_ADD_ELIGIBLE") && has(f, "NVF_LEGACY_STATIC_UNLIT") {
        (Mode::Add, "NVF_LEGACY_HW_DISPLAY_ADD")
    } else if has(f, "NVF_LEGACY_HW_ALPHA_ELIGIBLE") && has(f, "NVF_LEGACY_STATIC_UNLIT") {
        (Mode::AlphaMultiply, "NVF_LEGACY_HW_DISPLAY_ALPHA")
    } else if has(f, "NVF_LEGACY_HW_MULTIPLY_ELIGIBLE") && has(f, "BLEND_MULTIPLY") {
        (Mode::AlphaMultiply, "NVF_LEGACY_HW_DISPLAY_MULTIPLY")
    } else {
        state.variants.insert(id, None);
        return None;
    };
    if descriptor.multisample.count != 1 || f.targets.len() != 1 {
        state.variants.insert(id, None);
        return None;
    }
    let mut d = descriptor.clone();
    let f = d.fragment.as_mut()?;
    let t = f.targets[0].as_mut()?;
    let old_blend = t.blend?;
    t.format = TextureFormat::Rgba16Float;
    if mode == Mode::Add {
        t.blend = Some(BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
            alpha: old_blend.alpha,
        });
    }
    f.shader_defs.push(def.into());
    d.label = Some(format!("legacy-display-{def}").into());
    let v = (mode, cache.queue_render_pipeline(d));
    state.variants.insert(id, Some(v));
    Some(v)
}

fn conversion(cache: &PipelineCache, blit: &BlitPipeline, format: TextureFormat, encode: bool) -> CachedRenderPipelineId {
    let mut d = blit.specialize(BlitPipelineKey {
        target_format: format, blend_state: None, samples: 1, source_space: None,
        hdr: false, hdr_gamma22: false,
    });
    let def = if encode { "NVF_LEGACY_DISPLAY_ENCODE" } else { "NVF_LEGACY_DISPLAY_DECODE" };
    d.fragment.as_mut().unwrap().shader_defs.push(def.into());
    d.label = Some(def.into());
    cache.queue_render_pipeline(d)
}

fn convert(ctx: &mut RenderContext<'_, '_>, pipeline: &RenderPipeline, bind: &BindGroup, target: &TextureView, label: &'static str) {
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: target, depth_slice: None, resolve_target: None,
            ops: Operations { load: LoadOp::Clear(Default::default()), store: StoreOp::Store },
        })],
        depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind, &[]);
    pass.draw(0..3, 0..1);
}

// A floating target avoids quantizing gamma values at each blend. Separate
// additive runs from alpha/multiply: on an SDR UNORM destination addition
// saturates at 1 before a later nonadditive draw. For positive additions,
// saturating at the run boundary gives the same result as per-draw saturation.
pub(super) fn render(
    state: &mut DisplayBlendCache, world: &World, ctx: &mut RenderContext<'_, '_>,
    view: Entity, target: &ViewTarget, depth: &ViewDepthStencilTexture,
    phase: &SortedRenderPhase<Transparent3d>,
) -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ENABLED.get_or_init(|| std::env::var("NVF_RENDERER").is_ok_and(|v| v == "legacy")
        && !std::env::var("NVF_LEGACY_HW_BLEND").is_ok_and(|v| v == "0")) { return false; }
    let format = target.main_texture().format();
    if target.sampled_main_texture().is_some() || !matches!(format, TextureFormat::Rgba8Unorm | TextureFormat::Bgra8Unorm | TextureFormat::Rgba8UnormSrgb | TextureFormat::Bgra8UnormSrgb) {
        return false;
    }
    let Some(blit) = world.get_resource::<BlitPipeline>() else { return false; };
    let adapter = world.resource::<RenderAdapter>();
    let features = adapter.get_texture_format_features(TextureFormat::Rgba16Float);
    if !features.flags.contains(TextureFormatFeatureFlags::BLENDABLE)
        || !features.allowed_usages.contains(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING) { return false; }
    let cache = world.resource::<PipelineCache>();
    // Plan batches exactly as SortedRenderPhase::render_range does. A cold
    // alternate is a linear/reference draw, never invisible geometry.
    let mut draws = Vec::new();
    let mut index = 0;
    while index < phase.items.len() {
        let (_, item) = phase.items.get_index(index).unwrap();
        if item.batch_range.is_empty() { index += 1; continue; }
        let (mode, id) = alternate(cache, state, item.pipeline)
            .filter(|&(_, id)| cache.get_render_pipeline(id).is_some())
            .unwrap_or((Mode::Linear, item.pipeline));
        draws.push((index, mode, id));
        index += item.batch_range.len();
    }
    if !draws.iter().any(|d| d.1 != Mode::Linear) { return false; }

    let (encode, decode) = *state.conversions.entry(format).or_insert_with(|| (
        conversion(cache, blit, TextureFormat::Rgba16Float, true),
        conversion(cache, blit, format, false),
    ));
    let (Some(encode), Some(decode)) = (cache.get_render_pipeline(encode), cache.get_render_pipeline(decode)) else { return false; };
    let size = target.main_texture().size();
    if state.texture.as_ref().is_none_or(|(s, _, _)| *s != size) {
        let texture = ctx.render_device().create_texture(&TextureDescriptor {
            label: Some("legacy-display-transparent-target"), size, mip_level_count: 1,
            sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
        });
        let view = texture.create_view(&TextureViewDescriptor::default());
        state.texture = Some((size, texture, view));
    }
    let (_, _, display) = state.texture.as_ref().unwrap();
    let source = target.main_texture_view();
    let encode_bind = blit.create_bind_group(ctx.render_device(), source, cache);
    let decode_bind = blit.create_bind_group(ctx.render_device(), display, cache);
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let total = diagnostics.time_span(ctx.command_encoder(), "main_transparent_pass_3d");
    let draw_functions = world.resource::<DrawFunctions<Transparent3d>>();
    let mut draw_functions = draw_functions.write();
    draw_functions.prepare(world);

    let mut start = 0;
    let mut runs = 0usize;
    let mut hardware_draws = 0usize;
    while start < draws.len() {
        let mode = draws[start].1;
        let end = start + draws[start..].iter().take_while(|d| d.1 == mode).count();
        let hardware = mode != Mode::Linear;
        runs += 1;
        if hardware {
            hardware_draws += end - start;
            convert(ctx, encode, &encode_bind, display, "legacy_display_encode");
        }
        let attachment = if hardware {
            RenderPassColorAttachment {
                view: display, depth_slice: None, resolve_target: None,
                ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
            }
        } else { target.get_color_attachment() };
        {
            let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some(if hardware { "legacy_display_hardware" } else { "legacy_display_reference" }),
                color_attachments: &[Some(attachment)],
                depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
                timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
            });
            // Bound optional per-run timestamp/statistics usage. Total GPU span
            // above always includes every draw and both conversions.
            let run_diagnostics = if runs <= 8 { diagnostics } else { None };
            let span = run_diagnostics.pass_span(&mut pass, if hardware { "legacy_display_hardware" } else { "legacy_display_reference" });
            for &(index, _, id) in &draws[start..end] {
                let (_, item) = phase.items.get_index(index).unwrap();
                // Only the pipeline changes. Never mutate the phase's sort or
                // batch/indirect metadata, and never replay a draw.
                let selected = Transparent3d {
                    sorting_info: item.sorting_info, distance: item.distance, pipeline: id,
                    entity: item.entity, draw_function: item.draw_function,
                    batch_range: item.batch_range.clone(), extra_index: item.extra_index.clone(), indexed: item.indexed,
                };
                if let Err(err) = draw_functions.get_mut(item.draw_function).unwrap().draw(world, &mut pass, view, &selected) {
                    bevy_log::error!("Legacy display transparent draw: {err:?}");
                }
            }
            span.end(&mut pass);
        }
        if hardware {
            convert(ctx, decode, &decode_bind, source, "legacy_display_decode");
        }
        start = end;
    }
    total.end(ctx.command_encoder());
    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *TRACE.get_or_init(|| std::env::var_os("NVF_PLAY_TEST_PIPELINE_LOG").is_some()) {
        state.sample = state.sample.wrapping_add(1);
        if state.sample % 120 == 1 {
            bevy_log::info!("LR-003 hardware display view={view:?} hardware_batches={hardware_draws} reference_batches={} runs={runs}", draws.len() - hardware_draws);
        }
    }
    true
}
