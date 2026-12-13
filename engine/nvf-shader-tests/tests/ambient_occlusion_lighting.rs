//! The ambient occlusion in the lighting (nvforever ssao_lighting.rs, #2897 stage two):
//! `pbr_functions` with the display-value patch and the occlusion's hook, composed through
//! Bevy's shader cache and validated by Naga for each material shader that will read it,
//! with the shader def `NVF_AMBIENT_OCCLUSION` and without. No render device is created.
//!
//! With the def the composed module holds the occlusion's two bindings (group 0, bindings 43
//! and 44 of the mesh view bind group); without it neither, so the text compiled without the
//! def is the one compiled before the hook.

mod support;
use support::{Compiled, Compiler};

/// Whether the composed module declares group 0, binding `binding`.
fn binds(compiled: &Compiled, binding: u32) -> bool {
    compiled
        .module
        .global_variables
        .iter()
        .any(|(_, g)| g.binding.as_ref().is_some_and(|b| b.group == 0 && b.binding == binding))
}

fn has_fn(compiled: &Compiled, needle: &str) -> bool {
    compiled
        .module
        .functions
        .iter()
        .any(|(_, f)| f.name.as_deref().is_some_and(|n| n.contains(needle)))
}

#[test]
fn every_material_that_reads_the_occlusion_compiles_with_and_without_the_def() {
    let mut compiler = Compiler::with_ambient_occlusion_hook();
    // The shaders whose main pass calls the patched lighting and that the def reaches
    // (bevy_pbr's rule: they write depth; the landscape's blended layers, surface decals and
    // forward decals by opt-in). Water opts out, so it is not here.
    for (shader, extra) in [
        ("nvf_assets/nif_material.wesl", &[][..]),
        ("nvf_assets/nif_material.wesl", &["MAY_DISCARD"][..]),
        // The first-person arms and weapon (their depth squeezed, their lighting with the
        // shade light's algebra).
        ("nvf_assets/nif_material.wesl", &["FIRST_PERSON_DEPTH"][..]),
        ("nvf_assets/nif_material.wesl", &["FIRST_PERSON_DEPTH", "SHADE_LIGHT"][..]),
        ("nvforever/terrain.wesl", &[][..]),
        ("nvforever/grass.wesl", &[][..]),
        ("nvforever/tree.wesl", &["TREE_LEAVES"][..]),
        // The leaf cards' main pass takes the sun's shadow outside their crown (tree.rs).
        ("nvforever/tree.wesl", &["TREE_LEAVES", "NVF_CROWN_SHADOW"][..]),
        // Bevy's own fragment: the bark (tree.rs `BarkWind` has a vertex shader only),
        // StandardMaterial meshes that write depth, and forward decals (projected onto the
        // prepass depth surface).
        ("bevy_pbr/render/pbr.wesl", &[][..]),
        ("bevy_pbr/render/pbr.wesl", &["FORWARD_DECAL", "DEPTH_PREPASS"][..]),
        ("bevy_pbr/render/pbr.wesl", &["ENVIRONMENT_MAP"][..]),
    ] {
        for on in [false, true] {
            let mut defs = extra.to_vec();
            if on {
                defs.push("NVF_AMBIENT_OCCLUSION");
            }
            let compiled = compiler.compile(shader, &defs);
            assert_eq!(binds(&compiled, 43), on, "{shader} {defs:?}: the uniform at binding 43");
            // First-person shapes take no occlusion (ssao_lighting/hook.rs `LAMP_TEXT`): the
            // texture is not read, the uniform still is (the multi-bounce and lamps switches).
            let first_person = defs.contains(&"FIRST_PERSON_DEPTH");
            assert_eq!(binds(&compiled, 44), on && !first_person, "{shader} {defs:?}: the texture at binding 44");
            // The display-value sum takes the display version of the multi-bounce fit
            // (ssao_lighting.wesl `nvf_ao_multibounce_display`, which calls the linear fit).
            assert_eq!(
                has_fn(&compiled, "nvf_ao_multibounce_display"),
                on,
                "{shader} {defs:?}: the display-value multi-bounce fit iff NVF_AMBIENT_OCCLUSION"
            );
            assert!(
                compiled.module.entry_points.iter().any(|e| e.stage == naga::ShaderStage::Fragment),
                "{shader} {defs:?}: a fragment entry point"
            );
        }
    }
}

#[test]
fn environment_map_with_reflection_gate_and_ambient_occlusion_compiles() {
    let mut compiler = Compiler::with_reflection_gate();
    for extra in [
        &["ENVIRONMENT_MAP", "NVF_PBR_REFLECT"][..],
        &["ENVIRONMENT_MAP", "NVF_PBR_REFLECT", "FIRST_PERSON_DEPTH", "SHADE_LIGHT"][..],
    ] {
        for on in [false, true] {
            let mut defs = extra.to_vec();
            if on {
                defs.push("NVF_AMBIENT_OCCLUSION");
            }
            let compiled = compiler.compile("nvf_assets/nif_material.wesl", &defs);
            assert_eq!(binds(&compiled, 43), on, "{defs:?}: the uniform at binding 43");
            let first_person = defs.contains(&"FIRST_PERSON_DEPTH");
            assert_eq!(binds(&compiled, 44), on && !first_person, "{defs:?}: the texture at binding 44");
            assert_eq!(
                has_fn(&compiled, "nvf_ao_multibounce_linear"),
                on,
                "{defs:?}: linear multi-bounce helper present iff NVF_AMBIENT_OCCLUSION"
            );
            assert!(
                compiled.module.entry_points.iter().any(|e| e.stage == naga::ShaderStage::Fragment),
                "{defs:?}: a fragment entry point"
            );
        }
    }
}


// LR-001: compile actual NIF fragment, not a replacement shader. This representative
// fixture retains the full existing additive colour path; GPU/tonemap acceptance is separate.
#[test]
fn legacy_unlit_transparent_no_fade_compiles_to_spirv() {
    let mut compiler = Compiler::with_ambient_occlusion_hook();
    for legacy in [false, true] {
        for hdr in [false, true] {
            let mut defs = vec![
                "DEPTH_PREPASS", "VIEW_TRANSMISSION_TEXTURE", "VIEW_PROJECTION_PERSPECTIVE",
                "DISTANCE_FOG", "PREMULTIPLY_ALPHA", "BLEND_PREMULTIPLIED_ALPHA",
                "NVF_LEGACY_FAST_FALLOFF",
                if legacy { "NVF_LEGACY_NO_FADE" } else { "NVF_SOFT_FADE" },
            ];
            if hdr {
                defs.push("NVF_HDR");
            }
            if legacy {
                defs.push("NVF_LEGACY_STATIC_UNLIT");
            }
            let compiled = compiler.compile("nvf_assets/nif_material.wesl", &defs);
            assert_eq!(has_fn(&compiled, "apply_pbr_lighting"), !legacy, "{defs:?}");
            assert!(has_fn(&compiled, "unlit_surface_colour"));
            assert!(has_fn(&compiled, "falloff_opacity"));
            assert!(has_fn(&compiled, "add_display"));
            assert_eq!(has_fn(&compiled, "legacy_additive_fog"), legacy, "{defs:?}: only static unlit without in-shader tonemap");
            assert!(binds(&compiled, 24), "opaque transmission still required");
            // No other depth sampler is requested by this representative material.
            assert_eq!(binds(&compiled, 20), !legacy, "{defs:?}");
            naga::back::spv::write_vec(
                &compiled.module,
                &compiled.info,
                &naga::back::spv::Options::default(),
                Some(&naga::back::spv::PipelineOptions {
                    shader_stage: naga::ShaderStage::Fragment,
                    entry_point: "fragment".into(),
                }),
            ).expect("production additive fragment translates to SPIR-V");
        }
    }
    // LR-005: exercise the actual opaque fragment and production display-lighting hook
    // in the existing workflow test, including the unchanged Modern path.
    fn continues(block: &naga::Block) -> usize {
        block.iter().map(|statement| match statement {
            naga::Statement::Continue => 1,
            naga::Statement::Block(inner) => continues(inner),
            naga::Statement::If { accept, reject, .. } => continues(accept) + continues(reject),
            naga::Statement::Loop { body, continuing, .. } => continues(body) + continues(continuing),
            naga::Statement::Switch { cases, .. } => cases.iter().map(|case| continues(&case.body)).sum(),
            _ => 0,
        }).sum()
    }
    let mut baseline = None;
    for legacy in [false, true] {
        let mut defs = vec!["VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG"];
        if legacy {
            defs.push("NVF_LEGACY_SKIP_ZERO_LIGHT");
        }
        let compiled = compiler.compile("nvf_assets/nif_material.wesl", &defs);
        assert!(has_fn(&compiled, "apply_pbr_lighting"), "{defs:?}");
        let count: usize = compiled.module.functions.iter()
            .filter(|(_, f)| f.name.as_deref().is_some_and(|n| n.contains("nvf_apply_pbr_lighting")))
            .map(|(_, f)| continues(&f.body)).sum();
        if legacy {
            assert_eq!(count, baseline.expect("Modern compiled first") + 2, "one early-out for each local light loop");
        } else {
            baseline = Some(count);
        }
        naga::back::spv::write_vec(
            &compiled.module,
            &compiled.info,
            &naga::back::spv::Options::default(),
            Some(&naga::back::spv::PipelineOptions {
                shader_stage: naga::ShaderStage::Fragment,
                entry_point: "fragment".into(),
            }),
        ).expect("production opaque fragment translates to SPIR-V");
    }
    // The independently selected classical direct-light path must compose in the actual
    // NIF shader, including ordinary alpha-test and the observed in-shader tonemap path.
    // Use the display-colour lighting patch too, not the unpatched Bevy attenuation.
    let mut compiler = Compiler::with_legacy_display_lighting();
    let modern = compiler.compile("nvf_assets/nif_material.wesl", &["VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG"]);
    assert!(!has_fn(&modern, "evaluate_light"), "Modern has no Legacy Lit kernel");
    for (storage, extra) in [(true, vec![]), (true, vec!["MAY_DISCARD"]), (true, vec!["NVF_LEGACY_SKIP_ZERO_LIGHT"]), (true, vec!["TONEMAP_IN_SHADER", "TONEMAP_METHOD_LINEAR"]), (true, vec!["TONEMAP_IN_SHADER", "TONEMAP_METHOD_REINHARD"]), (true, vec!["TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"]), (true, vec!["MAY_DISCARD", "STANDARD_MATERIAL_NORMAL_MAP", "NVF_AMBIENT_OCCLUSION", "NVF_LEGACY_SKIP_ZERO_LIGHT", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"]), (false, vec!["MAY_DISCARD", "STANDARD_MATERIAL_NORMAL_MAP", "NVF_LEGACY_SKIP_ZERO_LIGHT", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"])] {
        let mut defs = vec!["VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG", "NVF_LEGACY_CLASSIC_LIGHT"];
        defs.extend(extra);
        let compiled = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
        assert!(has_fn(&compiled, "nvf_legacy_classic_highlight"), "{defs:?}");
        // The selected ambient function has no specular BRDF or cancellation; its only
        // remaining approximation is the diffuse non-world fallback.
        assert!(has_fn(&compiled, "evaluate_light"), "the standalone direct kernel composes: {defs:?}");
        let (_, ambient) = compiled.module.functions.iter().find(|(_, f)|
            f.name.as_deref().is_some_and(|n| n.contains("ambient_light")))
            .expect("ordinary lighting ambient function");
        let ambient_brdf_calls = ambient.body.iter().filter(|stmt| matches!(stmt, naga::Statement::Call { function, .. } if compiled.module.functions[*function].name.as_deref().is_some_and(|n| n.contains("F_AB")))).count();
        assert_eq!(ambient_brdf_calls, 1, "only diffuse ambient BRDF remains");
        naga::back::spv::write_vec(
            &compiled.module, &compiled.info, &naga::back::spv::Options::default(),
            Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into() }),
        ).expect("classical direct lighting fragment translates to SPIR-V");
        // Inspect the actual Naga output of the paired kernel, not just its name.
        let (_, prepare) = compiled.module.functions.iter().find(|(_, f)| f.name.as_deref().is_some_and(|n| n.contains("prepare_lit"))).expect("material-side lobe preparation");
        assert_eq!(prepare.arguments.len(), 6, "CPU lobe reaches the direct kernel");
        if defs.contains(&"STANDARD_MATERIAL_NORMAL_MAP") {
            assert!(has_fn(&compiled, "apply_normal_mapping"), "normal map remains active");
        }
    }

}
