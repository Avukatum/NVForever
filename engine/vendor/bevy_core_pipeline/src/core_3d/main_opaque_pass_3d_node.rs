use crate::{
    core_3d::Opaque3d,
    skybox::{SkyboxBindGroup, SkyboxPipelineId},
};
use bevy_camera::{MainPassResolutionOverride, Viewport};
use bevy_diagnostic::FrameCount;
use bevy_ecs::prelude::*;
use bevy_log::error;
#[cfg(feature = "trace")]
use bevy_log::info_span;
use bevy_render::{
    camera::ExtractedCamera,
    diagnostic::RecordDiagnostics,
    render_phase::ViewBinnedRenderPhases,
    render_resource::{PipelineCache, RenderPassDescriptor, StoreOp},
    renderer::{RenderContext, ViewQuery},
    view::{ExtractedView, ViewDepthStencilTexture, ViewTarget, ViewUniformOffset},
};

use super::AlphaMask3d;

pub fn main_opaque_pass_3d(
    world: &World,
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        &ViewDepthStencilTexture,
        Option<&SkyboxPipelineId>,
        Option<&SkyboxBindGroup>,
        &ViewUniformOffset,
        Option<&MainPassResolutionOverride>,
    )>,
    opaque_phases: Res<ViewBinnedRenderPhases<Opaque3d>>,
    alpha_mask_phases: Res<ViewBinnedRenderPhases<AlphaMask3d>>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let view_entity = view.entity();

    let (
        camera,
        extracted_view,
        target,
        depth,
        skybox_pipeline,
        skybox_bind_group,
        view_uniform_offset,
        resolution_override,
    ) = view.into_inner();

    let (Some(opaque_phase), Some(alpha_mask_phase)) = (
        opaque_phases.get(&extracted_view.retained_view_entity),
        alpha_mask_phases.get(&extracted_view.retained_view_entity),
    ) else {
        return;
    };

    #[cfg(feature = "trace")]
    let _main_opaque_pass_3d_span = info_span!("main_opaque_pass_3d").entered();

    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();

    let color_attachments = [Some(target.get_color_attachment())];
    let depth_stencil_attachment = Some(depth.get_attachment(StoreOp::Store));

    let mut render_pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("main_opaque_pass_3d"),
        color_attachments: &color_attachments,
        depth_stencil_attachment,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let pass_span = diagnostics.pass_span(&mut render_pass, "main_opaque_pass_3d");
    static COVERAGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // Sample all views in the same frame. A single per-pass counter can
    // repeatedly sample a reflection camera and miss the main camera entirely.
    let coverage_frame = world.get_resource::<FrameCount>().map(|n| n.0);
    if *COVERAGE.get_or_init(|| std::env::var("NVF_RENDERER").is_ok_and(|v| v == "legacy")
        && (std::env::var_os("NVF_PLAY_TEST_PIPELINE_LOG").is_some()
            || std::env::var("NVF_LEGACY_GPU_PASSES").is_ok_and(|v| v == "1")))
        && coverage_frame.is_some_and(|n| n % 120 == 1) {
        render_pass.enable_legacy_coverage();
    }

    if let Some(viewport) =
        Viewport::from_viewport_and_override(camera.viewport.as_ref(), resolution_override)
    {
        render_pass.set_camera_viewport(&viewport);
    }

    if !opaque_phase.is_empty() {
        #[cfg(feature = "trace")]
        let _opaque_main_pass_3d_span = info_span!("opaque_main_pass_3d").entered();
        if let Err(err) = opaque_phase.render(&mut render_pass, world, view_entity) {
            error!("Error encountered while rendering the opaque phase {err:?}");
        }
    }

    if !alpha_mask_phase.is_empty() {
        #[cfg(feature = "trace")]
        let _alpha_mask_main_pass_3d_span = info_span!("alpha_mask_main_pass_3d").entered();
        if let Err(err) = alpha_mask_phase.render(&mut render_pass, world, view_entity) {
            error!("Error encountered while rendering the alpha mask phase {err:?}");
        }
    }

    if let (Some(c), Some(frame)) = (render_pass.finish_legacy_coverage(), coverage_frame) {
        bevy_log::info!(
            "LR-005 opaque/cutout commands frame={frame} view={view_entity:?} lit={} reference={} (settings={} base={} view={} surface_or_shader={} unknown={}) other={} indirect_max_draws={} geometry[terrain,grass,leaves,bark,billboards]={:?} late_depth={}",
            c.lit_commands, c.reference_commands(), c.settings, c.base_material, c.view,
            c.surface_or_shader, c.unknown, c.other_commands, c.indirect_max_draws, c.land,
            world.get::<NvfLateDepth>(view_entity).is_some(),
        );
    }
    if let (Some(skybox_pipeline), Some(SkyboxBindGroup(skybox_bind_group))) =
        (skybox_pipeline, skybox_bind_group)
        && let Some(pipeline) = pipeline_cache.get_render_pipeline(skybox_pipeline.0)
    {
        render_pass.set_render_pipeline(pipeline);
        render_pass.set_bind_group(
            0,
            &skybox_bind_group.0,
            &[view_uniform_offset.offset, skybox_bind_group.1],
        );
        render_pass.draw(0..3, 0..1);
    }

    pass_span.end(&mut render_pass);
    drop(render_pass);
    // Both opaque and alpha-tested draws have stored reverse-Z. Decals,
    // water, transmission and transparent soft intersections run later.
    use crate::prepass::{NvfLateDepth, ViewPrepassTextures};
    if world.get::<NvfLateDepth>(view_entity).is_some()
        && let Some(textures) = world.get::<ViewPrepassTextures>(view_entity)
        && let Some(readable) = &textures.depth
    {
        ctx.command_encoder().copy_texture_to_texture(
            depth.texture().as_image_copy(),
            readable.texture.texture.as_image_copy(),
            textures.size,
        );
    }
}
