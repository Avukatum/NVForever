use crate::{
    core_3d::Transparent3d,
    oit::{resolve::OitResolvePipelineId, OrderIndependentTransparencySettings},
};
use bevy_camera::{MainPassResolutionOverride, Viewport};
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
            let mut start = 0;
            let mut groups = 0;
            let mut result = Ok(());
            while start < items.len() {
                let (_, first) = items.get_index(start).unwrap();
                if first.batch_range.is_empty() {
                    start += 1;
                    continue;
                }
                let key = (first.pipeline, first.draw_function);
                let mut end = start;
                let name = if groups >= 12 {
                    end = items.len();
                    "remaining".to_owned()
                } else {
                    while end < items.len() {
                        let (_, item) = items.get_index(end).unwrap();
                        if !item.batch_range.is_empty() && (item.pipeline, item.draw_function) != key {
                            break;
                        }
                        end += item.batch_range.len().max(1);
                    }
                    let mut name = format!("pipeline-{:?} draw-{}", first.pipeline, first.draw_function.0);
                    if let Some(descriptor) = cache.try_get_render_pipeline_descriptor(first.pipeline) {
                        if let Some(label) = descriptor.label.as_deref() {
                            name.push(' ');
                            name.push_str(&label.replace('/', "_"));
                        }
                        if let Some(fragment) = &descriptor.fragment {
                            for flag in ["BLEND_MULTIPLY", "BLEND_PREMULTIPLIED_ALPHA", "ALPHA_TO_COVERAGE", "NVF_SOFT_FADE", "ADD_LINEAR", "NVF_HAIR", "FIRST_PERSON_DEPTH", "REFRACT", "TERRAIN_LAYER", "DISTANCE_FOG"] {
                                if fragment.shader_defs.contains(&ShaderDefVal::from(flag)) {
                                    name.push(' ');
                                    name.push_str(flag);
                                }
                            }
                        }
                    }
                    name
                };
                let span = diagnostics.pass_span(&mut render_pass, name);
                // The normal sorted phase prepares draw functions exactly once.
                // Keep its identical batch iteration and error handling within each span.
                let mut index = start;
                while index < end.min(items.len()) {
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
                start = end;
                groups += 1;
            }
            result
        } else {
            transparent_phase.render(&mut render_pass, world, view_entity)
        };
        if let Err(err) = result {
            error!("Error encountered while rendering the transparent phase {err:?}");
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
