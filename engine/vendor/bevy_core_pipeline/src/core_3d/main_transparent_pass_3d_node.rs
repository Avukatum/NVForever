#[path = "legacy_transparent_windows.rs"]
mod legacy_transparent_windows;
#[path = "legacy_display_blend.rs"]
mod legacy_display_blend;

// The public render system is registered by Core3d and OIT (and can be
// scheduled by other crates), so its Local parameter type must be public.
pub use legacy_display_blend::{legacy_snapshot_unused, prewarm_legacy_display, DisplayBlendCache};
pub(super) use legacy_display_blend::DisplayPipelines;

use std::collections::HashMap;
use crate::{
    core_3d::Transparent3d,
    oit::{resolve::OitResolvePipelineId, OrderIndependentTransparencySettings},
};
use bevy_camera::{MainPassResolutionOverride, Viewport};
use bevy_diagnostic::FrameCount;
use bevy_render::render_phase::LegacyDrawCoverage;
use bevy_ecs::prelude::*;
use bevy_log::error;
use bevy_shader::ShaderDefVal;
#[cfg(feature = "trace")]
use bevy_log::info_span;
use bevy_render::{
    camera::ExtractedCamera,
    diagnostic::RecordDiagnostics,
    render_phase::{DrawFunctions, ViewSortedRenderPhases},
    render_resource::{PipelineCache, RenderPassDescriptor, StoreOp},
    renderer::{RenderContext, ViewQuery},
    view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
};

fn report_coverage(world: &World, view: Entity, frame: u32, path: &str, c: &LegacyDrawCoverage) {
    if std::env::var("NVF_LEGACY_HOME_TIMING").is_ok_and(|v| v == "1")
        || std::env::var("NVF_LEGACY_PREMUL_LIT").is_ok_and(|v| v == "1") {
        bevy_log::info!("E025 premul actual frame={frame} view={view:?} role={} path={path} categories[lit,control,settings,view,rejected] commands={:?} direct_instances={:?} indirect_max_draws={:?}",
            crate::prepass::legacy_role(world, view), c.premul_commands, c.premul_instances, c.premul_indirect_max);
    }
    bevy_log::info!(
        "LR-006 transparent commands frame={frame} view={view:?} role={} path={path} land_blend[lit,reference]={:?} surfaces[nif,actor,special,sky,unknown]={:?} geometry[folded,grass,leaves,bark,billboards]={:?} lit={} reference={} (settings={} base={} view={} surface_or_shader={} unknown={}) other={} indirect_max_draws={}",
        crate::prepass::legacy_role(world, view), c.separate, c.surfaces, c.land, c.lit_commands, c.reference_commands(),
        c.settings, c.base_material, c.view, c.surface_or_shader, c.unknown, c.other_commands, c.indirect_max_draws,
    );
}

pub fn main_transparent_pass_3d(
    world: &World,
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        &ViewDepthStencilTexture,
        Option<&MainPassResolutionOverride>,
        Has<OrderIndependentTransparencySettings>,
        Option<&OitResolvePipelineId>,
    )>,
    transparent_phases: Res<ViewSortedRenderPhases<Transparent3d>>,
    mut ctx: RenderContext,
    mut cursors: Local<HashMap<Entity, usize>>,
    mut display: Local<DisplayBlendCache>,
) {
    let view_entity = view.entity();

    let (
        camera,
        extracted_view,
        target,
        depth,
        resolution_override,
        has_oit,
        oit_resolve_pipeline_id,
    ) = view.into_inner();

    let Some(transparent_phase) = transparent_phases.get(&extracted_view.retained_view_entity)
    else {
        return;
    };

    if !transparent_phase.items.is_empty() {
        #[cfg(feature = "trace")]
        let _main_transparent_pass_3d_span = info_span!("main_transparent_pass_3d").entered();

        let diagnostics = ctx.diagnostic_recorder();
        let diagnostics = diagnostics.as_deref();

        if has_oit {
            // We can't run transparent phase if OitResolvePipelineId is not ready
            // Otherwise we will write to `oit_atomic_counter` and `oit_heads` buffer without resetting them
            // which causes corrupted linked list(can have circular references) on the next pass
            let Some(oit_resolve_pipeline_id) = oit_resolve_pipeline_id else {
                return;
            };
            let pipeline_cache = world.resource::<PipelineCache>();
            if pipeline_cache
                .get_render_pipeline(oit_resolve_pipeline_id.0)
                .is_none()
            {
                return;
            }
        }

        // The helper uses the original sorted list, draws each batch once and
        // changes encoding only across contiguous compatible runs. If an
        // alternate pipeline is cold/unsupported it draws the reference.
        if !has_oit && !camera.hdr && camera.viewport.is_none()
            && resolution_override.is_none()
            && legacy_display_blend::render(
                &mut display, world, &mut ctx, view_entity, target, depth, transparent_phase,
            )
        {
            return;
        }

        let mut render_pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("main_transparent_pass_3d"),
            color_attachments: &[Some(target.get_color_attachment())],
            // NOTE: For the transparent pass we load the depth buffer. There should be no
            // need to write to it, but store is set to `true` as a workaround for issue #3776,
            // https://github.com/bevyengine/bevy/issues/3776
            // so that wgpu does not clear the depth buffer.
            // As the opaque and alpha mask passes run first, opaque meshes can occlude
            // transparent ones.
            depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let pass_span = diagnostics.pass_span(&mut render_pass, "main_transparent_pass_3d");

        if let Some(viewport) =
            Viewport::from_viewport_and_override(camera.viewport.as_ref(), resolution_override)
        {
            render_pass.set_camera_viewport(&viewport);
        }

        let frame = world.get_resource::<FrameCount>().map_or(0, |f| f.0);
        if LegacyDrawCoverage::sample_frame(frame) { render_pass.enable_legacy_coverage(); }

        // Profile contiguous runs only: never reorder transparent draws or split a batch.
        // Nested pass statistics queries are not legal, so leave that mode untouched.
        let detail = diagnostics.is_some()
            && std::env::var("NVF_LEGACY_TRANSPARENT_DETAIL").is_ok_and(|v| v == "1")
            && !std::env::var("NVF_PLAY_TEST_PROFILE_STATS").is_ok_and(|v| v.trim() == "1");
        let result = if detail {
            let items = &transparent_phase.items;
            let cache = world.resource::<PipelineCache>();
            let draw_functions = world.resource::<DrawFunctions<Transparent3d>>();
            let mut draw_functions = draw_functions.write();
            draw_functions.prepare(world);
            let runs = legacy_transparent_windows::runs(items.len(), |index| {
                let (_, item) = items.get_index(index).unwrap();
                ((item.pipeline, item.draw_function), item.batch_range.len())
            });
            // Per-view rotation, independent of how many other views render this frame.
            // Retain a small bounded set of cursors for diagnostic-only camera churn.
            if cursors.len() > 64 {
                cursors.clear();
            }
            let cursor = cursors.entry(view_entity).or_default();
            let windows = legacy_transparent_windows::windows(runs.len(), cursor);
            let mut result = Ok(());
            for window in windows {
                let run = &runs[window.runs.start];
                let end = runs[window.runs.end - 1].end;
                let start = run.start;
                let name = if window.detailed {
                    let (_, first) = items.get_index(start).unwrap();
                    let mut name = format!(
                        "legacy-run v={:?} r={}-of-{} items={}..{} calls={} instances={} first={:?} main_bits={} view_bits={} pipeline-{:?} draw-{}",
                        view_entity, window.runs.start, runs.len(), start, end,
                        run.calls, run.instances, first.entity.1.id(), first.entity.1.id().to_bits(), extracted_view.retained_view_entity.main_entity.id().to_bits(), first.pipeline, first.draw_function.0,
                    );
                    name.push_str(&format!(" role={}", crate::prepass::legacy_role(world, view_entity)));
                    if let Some(descriptor) = cache.try_get_render_pipeline_descriptor(first.pipeline) {
                        if let Some(label) = descriptor.label.as_deref() {
                            name.push(' ');
                            name.push_str(&label.replace('/', "_"));
                        }
                        if let Some(depth) = &descriptor.depth_stencil {
                            name.push_str(&format!(" depth_write={:?} depth_compare={:?}", depth.depth_write_enabled, depth.depth_compare));
                        }
                        if let Some(fragment) = &descriptor.fragment {
                            for flag in ["NVF_LEGACY_WORLD_LIT", "BLEND_MULTIPLY", "BLEND_PREMULTIPLIED_ALPHA", "ALPHA_TO_COVERAGE", "NVF_SOFT_FADE", "NVF_LEGACY_NO_FADE", "NVF_LEGACY_STATIC_UNLIT", "ADD_LINEAR", "NVF_HAIR", "FIRST_PERSON_DEPTH", "REFRACT", "TERRAIN_LAYER", "DISTANCE_FOG", "DEPTH_PREPASS", "TONEMAP_IN_SHADER", "NVF_PHYSICAL_PBR", "NVF_LEGACY_FAST_FALLOFF"] {
                                if fragment.shader_defs.contains(&ShaderDefVal::from(flag)) {
                                    name.push(' ');
                                    name.push_str(flag);
                                }
                            }
                        }
                    }
                    name
                } else {
                    let calls: usize = runs[window.runs.clone()].iter().map(|r| r.calls).sum();
                    format!(
                        "legacy-coarse v={:?} r={}..{}-of-{} items={}..{} calls={}",
                        view_entity, window.runs.start, window.runs.end, runs.len(), start, end, calls,
                    )
                };
                let span = diagnostics.pass_span(&mut render_pass, name);
                // Preserve the original sorted phase's draw order, batch jumps and
                // single prepare. Windows partition runs; only timestamp boundaries change.
                let mut index = start;
                while index < end {
                    let (_, item) = items.get_index(index).unwrap();
                    if item.batch_range.is_empty() {
                        index += 1;
                    } else {
                        let draw = draw_functions.get_mut(item.draw_function).unwrap();
                        result = draw.draw(world, &mut render_pass, view_entity, item);
                        if result.is_err() { break; }
                        index += item.batch_range.len();
                    }
                }
                span.end(&mut render_pass);
                if result.is_err() { break; }
            }
            result
        } else {
            transparent_phase.render(&mut render_pass, world, view_entity)
        };
        if let Err(err) = result {
            error!("Error encountered while rendering the transparent phase {err:?}");
        }

        if let Some(c) = render_pass.finish_legacy_coverage() {
            report_coverage(world, view_entity, frame, "standard", &c);
        }
        pass_span.end(&mut render_pass);
    }

    // WebGL2 quirk: if ending with a render pass with a custom viewport, the viewport isn't
    // reset for the next render pass so add an empty render pass without a custom viewport
    #[cfg(all(feature = "webgl", target_arch = "wasm32", not(feature = "webgpu")))]
    if camera.viewport.is_some() {
        #[cfg(feature = "trace")]
        let _reset_viewport_pass_3d = info_span!("reset_viewport_pass_3d").entered();
        let pass_descriptor = RenderPassDescriptor {
            label: Some("reset_viewport_pass_3d"),
            color_attachments: &[Some(target.get_color_attachment())],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        };

        ctx.command_encoder().begin_render_pass(&pass_descriptor);
    }
}
