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
    compact_display_variants();
    // The Legacy package workflow runs this test by exact name.
    e024_grass_single_sample_mask_matches_depth_in_both_lighting_paths();
    e024_separate_land_preserves_interfaces_and_uses_the_shipped_lights_layout();
    e025_premultiplied_shader_matrix();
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
    // E020: compile the actual selected ordinary NIF fragment with the same
    // display hook as production; never inject the rejected E019 hybrid here.
    let mut compiler = Compiler::with_legacy_display_lighting();
    let reference = compiler.compile_view("nvf_assets/nif_material.wesl",
        &["VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG"], false);
    assert!(has_fn(&reference, "apply_pbr_lighting"));
    assert!(!has_fn(&reference, "shade_world"));
    for storage in [false, true] {
        for extra in [
            vec![],
            vec!["MAY_DISCARD", "STANDARD_MATERIAL_NORMAL_MAP"],
            vec!["MAY_DISCARD", "STANDARD_MATERIAL_NORMAL_MAP", "DEPTH_PREPASS", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"],
            vec!["STANDARD_MATERIAL_NORMAL_MAP", "NVF_AMBIENT_OCCLUSION", "NVF_SUN_VISIBILITY", "NVF_CLOUD_VISIBILITY", "DEPTH_PREPASS"],
        ] {
            let mut defs = vec!["VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG", "NVF_LEGACY_WORLD_LIT"];
            defs.extend(extra);
            if !storage { defs.push("LEGACY_GL_PCF"); }
            let compiled = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
            assert!(has_fn(&compiled, "shade_world"), "{defs:?}");
            for rejected in ["apply_pbr_lighting", "nvf_apply_pbr_lighting", "evaluate_light", "prepare_lit", "EnvBRDFApprox", "D_GGX", "F_AB"] {
                assert!(!has_fn(&compiled, rejected), "unexpected {rejected}: {defs:?}");
            }
            assert!(!compiled.module.types.iter().any(|(_, t)| t.name.as_deref().is_some_and(|n| n.contains("LightingInput"))), "{defs:?}");
            assert!(compiled.module.types.iter().any(|(_, t)| t.name.as_deref().is_some_and(|n| n.contains("LegacyMaterialSample"))), "{defs:?}");
            if defs.contains(&"STANDARD_MATERIAL_NORMAL_MAP") {
                assert!(has_fn(&compiled, "apply_normal_mapping"), "normal map remains active");
            }
            naga::back::spv::write_vec(
                &compiled.module, &compiled.info, &naga::back::spv::Options::default(),
                Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into() }),
            ).expect("E020 actual selected Lit fragment translates to SPIR-V");
            // Desktop GL's uniform-buffer variant, without optional contact-depth
            // sampling. Full hardware pipeline validation remains a separate gate.
            #[cfg(feature = "legacy-gl-depth")]
            if !storage && !defs.contains(&"NVF_AMBIENT_OCCLUSION") {
                use naga::{back::glsl, proc::BoundsCheckPolicies};
                let mut source = String::new();
                let options = glsl::Options { version: glsl::Version::Desktop(450), ..Default::default() };
                let pipeline = glsl::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into(), multiview: None };
                glsl::Writer::new(&mut source, &compiled.module, &compiled.info, &options, &pipeline, BoundsCheckPolicies::default())
                    .expect("E020 desktop GL writer").write().expect("E020 desktop GLSL");
                assert!(source.contains("shade_world") && !source.contains("apply_pbr_lighting"));
                if std::env::var_os("NVF_LEGACY_GLSLANG").is_some() {
                    let path = std::env::temp_dir().join(format!("nvf-e020-lit-{}.frag", std::process::id()));
                    std::fs::write(&path, &source).expect("write selected GLSL");
                    let result = std::process::Command::new("glslangValidator").arg("-S").arg("frag").arg(&path).output().expect("GLSL validator");
                    let _ = std::fs::remove_file(path);
                    assert!(result.status.success(), "{}\n{}\n{source}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
                }
            }
        }
    }
    // Exercise the actual hot SDR additive path, not only the no-tonemap variant.
    for storage in [false, true] {
        let defs = ["NVF_LEGACY_STATIC_UNLIT", "NVF_LEGACY_NO_FADE", "VIEW_TRANSMISSION_TEXTURE", "VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG", "PREMULTIPLY_ALPHA", "BLEND_PREMULTIPLIED_ALPHA", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"];
        let compiled = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
        assert!(!has_fn(&compiled, "apply_pbr_lighting"));
        assert!(has_fn(&compiled, "add_display") && binds(&compiled, 24));
        naga::back::spv::write_vec(&compiled.module, &compiled.info, &naga::back::spv::Options::default(),
            Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into() })).expect("E020 SDR additive SPIR-V");
    }
    // Observed E019 GL opaque definition combination (capability is not a
    // reason to disable the ordinary world family). Exercise both material
    // families and Vulkan's optional indexed RGB binding.
    for storage in [false, true] {
        for no_specular in [false, true] {
            let mut defs = vec!["NVF_LEGACY_WORLD_LIT", "VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG",
                "DEPTH_PREPASS", "VIEW_TRANSMISSION_TEXTURE", "MAY_DISCARD", "STANDARD_MATERIAL_NORMAL_MAP",
                "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE", "IRRADIANCE_VOLUMES_ARE_USABLE"];
            if storage { defs.push("NVF_LEGACY_CPU_LIGHT_RGB"); } else { defs.push("LEGACY_GL_PCF"); }
            if no_specular { defs.push("NVF_LEGACY_NO_SPECULAR"); }
            let compiled = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
            assert!(has_fn(&compiled, "shade_world") && !has_fn(&compiled, "apply_pbr_lighting"));
            assert_eq!(has_fn(&compiled, "finite_highlight_direction"), !no_specular);
            assert_eq!(binds(&compiled, 53), storage && !no_specular);
            naga::back::spv::write_vec(&compiled.module, &compiled.info, &naga::back::spv::Options::default(),
                Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into() })).expect("E020 actual E019-like variant SPIR-V");
            #[cfg(feature = "legacy-gl-depth")]
            if !storage { e020_glsl(&compiled, "fragment", if no_specular { "no-spec" } else { "lit" }); }
        }
        for kind in ["NVF_LEGACY_HW_DISPLAY_ADD", "NVF_LEGACY_HW_DISPLAY_ALPHA", "NVF_LEGACY_HW_DISPLAY_MULTIPLY"] {
            let mut defs = vec![kind, "VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG", "DEPTH_PREPASS",
                "VIEW_TRANSMISSION_TEXTURE", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"];
            if !storage { defs.push("LEGACY_GL_PCF"); }
            if kind == "NVF_LEGACY_HW_DISPLAY_ADD" {
                defs.extend(["NVF_LEGACY_STATIC_UNLIT", "NVF_LEGACY_NO_FADE", "PREMULTIPLY_ALPHA", "BLEND_PREMULTIPLIED_ALPHA"]);
            } else if kind == "NVF_LEGACY_HW_DISPLAY_ALPHA" {
                defs.extend(["NVF_LEGACY_STATIC_UNLIT", "NVF_LEGACY_NO_FADE"]);
            } else {
                defs.extend(["PREMULTIPLY_ALPHA", "BLEND_MULTIPLY"]);
            }
            let compiled = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
            assert!(!has_fn(&compiled, "add_display"), "{defs:?}");
            assert!(!binds(&compiled, 24), "hardware blending must not read the opaque snapshot: {defs:?}");
            if kind == "NVF_LEGACY_HW_DISPLAY_MULTIPLY" { assert!(!has_fn(&compiled, "multiply_factor")); }
            naga::back::spv::write_vec(&compiled.module, &compiled.info, &naga::back::spv::Options::default(),
                Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into() })).expect("E020 hardware blend SPIR-V");
            #[cfg(feature = "legacy-gl-depth")]
            if !storage { e020_glsl(&compiled, "fragment", kind); }
        }
    }

}

#[cfg(feature = "legacy-gl-depth")]
fn e020_glsl(compiled: &support::Compiled, entry: &str, name: &str) {
    use naga::{back::glsl, proc::BoundsCheckPolicies};
    let mut source = String::new();
    let options = glsl::Options { version: glsl::Version::Desktop(450), ..Default::default() };
    let pipeline = glsl::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: entry.into(), multiview: None };
    glsl::Writer::new(&mut source, &compiled.module, &compiled.info, &options, &pipeline, BoundsCheckPolicies::default())
        .expect("E020 desktop GL writer").write().expect("E020 desktop GLSL");
    if std::env::var_os("NVF_LEGACY_GLSLANG").is_some() {
        let path = std::env::temp_dir().join(format!("nvf-e020-{}-{name}.frag", std::process::id()));
        std::fs::write(&path, &source).expect("write selected GLSL");
        let result = std::process::Command::new("glslangValidator").arg("-S").arg("frag").arg(&path).output().expect("GLSL validator");
        let _ = std::fs::remove_file(path);
        assert!(result.status.success(), "{}\n{}\n{source}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
    }
}

// The alternate inherits the real mesh vertex shader and explicit layout.
// Compare the Naga interfaces, not source names or the number of WESL imports.
fn check_card_interface(vertex: &Compiled, reference: &Compiled, card: &Compiled, storage: bool) {
    check_varyings(vertex, card, true);
    check_resource_subset(reference, card, storage);
}

fn check_varyings(vertex: &Compiled, card: &Compiled, reduced: bool) {
    use naga::{Binding, ShaderStage, TypeInner};
    let producer = vertex.module.entry_points.iter().find(|e| e.stage == ShaderStage::Vertex).unwrap();
    let consumer = card.module.entry_points.iter().find(|e| e.stage == ShaderStage::Fragment).unwrap();
    let TypeInner::Struct { members: outputs, .. } = &vertex.module.types[producer.function.result.as_ref().unwrap().ty].inner else { panic!("mesh output") };
    let TypeInner::Struct { members: inputs, .. } = &card.module.types[consumer.function.arguments[0].ty].inner else { panic!("card input") };
    for input in inputs {
        if let Some(Binding::Location { location, .. }) = &input.binding {
            let output = outputs.iter().find(|o| o.binding == input.binding)
                .unwrap_or_else(|| panic!("location {location} missing or interpolation mismatch"));
            assert_eq!(vertex.module.types[output.ty].inner, card.module.types[input.ty].inner);
        }
    }
    if reduced { assert!(inputs.len() < outputs.len()); }
    else { assert_eq!(inputs.len(), outputs.len()); }
}

fn check_resource_subset(reference: &Compiled, card: &Compiled, storage: bool) {
    use naga::{AddressSpace, TypeInner};
    let mut counts = [0; 3];
    for (_, global) in card.module.global_variables.iter() {
        let Some(binding) = global.binding.as_ref() else { continue };
        assert!(binding.group < 4);
        let old = reference.module.global_variables.iter().find(|(_, g)| g.binding.as_ref() == Some(binding))
            .unwrap_or_else(|| panic!("new binding {binding:?}")).1;
        assert_eq!(old.space, global.space);
        match global.space {
            AddressSpace::Uniform => counts[0] += 1,
            AddressSpace::Storage { .. } => assert!(storage, "storage binding {binding:?} on the uniform path"),
            AddressSpace::Handle => match card.module.types[global.ty].inner {
                TypeInner::Image { .. } => counts[1] += 1,
                TypeInner::Sampler { .. } => counts[2] += 1,
                _ => panic!("unexpected resource at {binding:?}"),
            },
            _ => {}
        }
    }
    // Fragment-stage resources actually referenced (not the whole bind group).
    assert!(counts[0] <= 12 && counts[1] <= 16 && counts[2] <= 16, "{counts:?}");
}

// E021: exercise the production WESL paths, including the actual SDR clip
// patch. Compare emitted code against the same E020 variant, not a stub.
fn compact_display_variants() {
    fn spirv(shader: &Compiled, entry: &str) -> usize {
        naga::back::spv::write_vec(
            &shader.module, &shader.info, &naga::back::spv::Options::default(),
            Some(&naga::back::spv::PipelineOptions {
                shader_stage: naga::ShaderStage::Fragment, entry_point: entry.into(),
            }),
        ).expect("E021 production SPIR-V").len()
    }
    let mut compiler = Compiler::with_legacy_display_lighting();
    for storage in [false, true] {
        for name in ["nvforever/grass.wesl", "nvforever/terrain.wesl"] {
            let mut land = vec!["NVF_LEGACY_WORLD_LIT", "DEPTH_PREPASS", "VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG"];
            if name.contains("grass") { land.extend(["NVF_LEGACY_NO_SPECULAR", "NVF_LEGACY_GRASS", "MAY_DISCARD"]); }
            else { land.push("STANDARD_MATERIAL_NORMAL_MAP"); }
            if !storage { land.push("LEGACY_GL_PCF"); }
            let shader = compiler.compile_view(name, &land, storage);
            assert!(has_fn(&shader, "shade_world") && !has_fn(&shader, "apply_pbr_lighting"));
            assert!(!has_fn(&shader, "shade_weighted"));
            if name.contains("grass") {
                assert!(has_fn(&shader, "base_color_texel"));
                assert!(!has_fn(&shader, "pbr_input_from_standard_material"));
                assert!(!has_fn(&shader, "finite_highlight_direction"));
                assert!(!binds(&shader, 53));
                for extra in [
                    &["VISIBILITY_RANGE_DITHER", "NVF_AMBIENT_OCCLUSION", "NVF_LEGACY_GRASS_MASK"][..],
                    &["GRASS_COVERAGE", "MULTISAMPLED", "NVF_CANOPY"],
                    &["PREPASS_COVERAGE", "MULTISAMPLED"],
                ] {
                    let mut variant = land.clone();
                    variant.extend_from_slice(extra);
                    let compiled = compiler.compile_view(name, &variant, storage);
                    spirv(&compiled, "fragment");
                    #[cfg(feature = "legacy-gl-depth")]
                    if !storage { e020_glsl(&compiled, "fragment", "grass-coverage"); }
                }
            } else {
                assert!(has_fn(&shader, "finite_highlight_direction"));
            }
            spirv(&shader, "fragment");
            #[cfg(feature = "legacy-gl-depth")]
            if !storage { e020_glsl(&shader, "fragment", "land"); }
        }
        // A real no-cut specialization must lose the holes texture and the
        // extension's discard while preserving Mask and instance dither.
        for extra in [
            vec![],
            vec!["MAY_DISCARD", "STANDARD_MATERIAL_NORMAL_MAP"],
            vec!["VISIBILITY_RANGE_DITHER", "NVF_LEGACY_FAST_FALLOFF"],
            vec!["BLEND_PREMULTIPLIED_ALPHA", "PREMULTIPLY_ALPHA"],
            vec!["BLEND_PREMULTIPLIED_ALPHA", "PREMULTIPLY_ALPHA", "NVF_LEGACY_HW_DISPLAY_ADD", "NVF_LEGACY_DISPLAY_LIT"],
        ] {
            let mut defs = vec!["NVF_LEGACY_WORLD_LIT", "DEPTH_PREPASS", "DISTANCE_FOG",
                "VIEW_PROJECTION_PERSPECTIVE", "VIEW_TRANSMISSION_TEXTURE"];
            if !storage { defs.push("LEGACY_GL_PCF"); }
            defs.extend(extra);
            let full = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
            assert!(has_fn(&full, "holes_alpha") && has_fn(&full, "falloff_opacity"));
            defs.push("NVF_LEGACY_PLAIN_SURFACE");
            let plain = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
            check_resource_subset(&full, &plain, storage);
            assert!(!has_fn(&plain, "holes_alpha") && !has_fn(&plain, "falloff_opacity"));
            assert!(!has_fn(&plain, "soft_fade") && !has_fn(&plain, "shade_weighted"));
            assert!(has_fn(&plain, "alpha_discard"));
            assert_eq!(has_fn(&plain, "visibility_range_dither"), defs.contains(&"VISIBILITY_RANGE_DITHER"));
            assert_eq!(binds(&plain, 24), defs.contains(&"BLEND_PREMULTIPLIED_ALPHA") && !defs.contains(&"NVF_LEGACY_HW_DISPLAY_ADD"));
            if defs.contains(&"BLEND_PREMULTIPLIED_ALPHA") { assert!(has_fn(&plain, "legacy_additive_fog")); }
            let code = naga::back::spv::write_vec(&plain.module, &plain.info, &naga::back::spv::Options::default(),
                Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Fragment, entry_point: "fragment".into() })).unwrap();
            let mut pc = 5;
            let mut kill = false;
            while pc < code.len() {
                kill |= (code[pc] & 0xffff) == 252; // SPIR-V OpKill
                pc += (code[pc] >> 16) as usize;
            }
            assert_eq!(kill, defs.contains(&"MAY_DISCARD") || defs.contains(&"VISIBILITY_RANGE_DITHER"), "{defs:?}");
            #[cfg(feature = "legacy-gl-depth")]
            if !storage { e020_glsl(&plain, "fragment", "plain"); }
        }
        let depth_defs = ["PREPASS_PIPELINE", "DEPTH_PREPASS", "MAY_DISCARD", "VISIBILITY_RANGE_DITHER", "NVF_LEGACY_MASK_DEPTH"];
        let depth = compiler.compile_view("nvf_assets/nif_prepass.wesl", &depth_defs, storage);
        let vertex = compiler.compile_view("bevy_pbr/prepass/prepass.wesl", &depth_defs, storage);
        assert!(!has_fn(&depth, "holes_alpha"));
        check_varyings(&vertex, &depth, false);
        let full = compiler.compile_view("nvf_assets/nif_prepass.wesl", &depth_defs[..4], storage);
        check_resource_subset(&full, &depth, storage);
        spirv(&depth, "fragment");
        naga::back::spv::write_vec(&vertex.module, &vertex.info, &naga::back::spv::Options::default(),
            Some(&naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Vertex, entry_point: "vertex".into() })).expect("mask vertex");
        #[cfg(feature = "legacy-gl-depth")]
        if !storage { e020_glsl(&depth, "fragment", "mask"); }
        for extra in [
            vec!["NVF_LEGACY_LINEAR_RIG", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_LINEAR", "DEBAND_DITHER", "MULTISAMPLED"],
            vec!["NVF_LEGACY_LINEAR_RIG", "NVF_LEGACY_NO_SPECULAR"],
            vec!["NVF_LEGACY_DISPLAY_LIT", "NVF_LEGACY_HW_DISPLAY_ALPHA", "DISTANCE_FOG"],
            vec!["NVF_LEGACY_DISPLAY_LIT", "NVF_LEGACY_HW_DISPLAY_ADD", "BLEND_PREMULTIPLIED_ALPHA", "PREMULTIPLY_ALPHA", "DISTANCE_FOG"],
            vec!["NVF_LEGACY_DISPLAY_LIT", "NVF_LEGACY_HW_DISPLAY_ADD", "BLEND_PREMULTIPLIED_ALPHA", "PREMULTIPLY_ALPHA", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"],
        ] {
            let mut defs = vec!["NVF_LEGACY_WORLD_LIT", "VIEW_TRANSMISSION_TEXTURE", "VIEW_PROJECTION_PERSPECTIVE"];
            if !storage { defs.push("LEGACY_GL_PCF"); }
            defs.extend(extra);
            let shader = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
            assert!(has_fn(&shader, "shade_world") && !has_fn(&shader, "apply_pbr_lighting"));
            assert!(!binds(&shader, 24), "unexpected snapshot read {defs:?}");
            let reference: Vec<_> = defs.iter().copied().filter(|d| !d.starts_with("NVF_LEGACY_HW_DISPLAY_") && *d != "NVF_LEGACY_DISPLAY_LIT").collect();
            let linear = compiler.compile_view("nvf_assets/nif_material.wesl", &reference, storage);
            check_resource_subset(&linear, &shader, storage);
            assert_eq!(binds(&linear, 24), defs.contains(&"NVF_LEGACY_HW_DISPLAY_ADD"), "snapshot {defs:?}");
            spirv(&shader, "fragment");
            #[cfg(feature = "legacy-gl-depth")]
            if !storage { e020_glsl(&shader, "fragment", "e022"); }
        }
    }
    for def in ["NVF_LEGACY_SDR_ENCODE", "NVF_LEGACY_SDR_DECODE", "NVF_LEGACY_DISPLAY_ENCODE", "NVF_LEGACY_DISPLAY_DECODE"] {
        let blit = compiler.compile_view("bevy_core_pipeline/blit/blit.wesl", &[def], false);
        assert!(binds(&blit, 0));
        spirv(&blit, "fs_main");
        #[cfg(feature = "legacy-gl-depth")]
        e020_glsl(&blit, "fs_main", def);
    }
    for storage in [false, true] {
        for kind in ["NVF_LEGACY_HW_DISPLAY_ADD", "NVF_LEGACY_HW_DISPLAY_ALPHA", "NVF_LEGACY_HW_DISPLAY_MULTIPLY"] {
            let mut base = vec![kind, "VIEW_PROJECTION_PERSPECTIVE", "DEPTH_PREPASS", "VIEW_TRANSMISSION_TEXTURE"];
            if !storage { base.push("LEGACY_GL_PCF"); }
            if kind.ends_with("MULTIPLY") {
                base.extend(["PREMULTIPLY_ALPHA", "BLEND_MULTIPLY"]);
            } else {
                base.extend(["NVF_LEGACY_STATIC_UNLIT", "NVF_LEGACY_NO_FADE"]);
                if kind.ends_with("ADD") { base.extend(["PREMULTIPLY_ALPHA", "BLEND_PREMULTIPLIED_ALPHA"]); }
            }
            let tone = ["DISTANCE_FOG", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"];
            let mut reference = base.clone();
            reference.extend(tone);
            let shader = "nvf_assets/nif_material.wesl";
            let original = compiler.compile_view(shader, &reference, storage);
            let words = spirv(&original, "fragment");
            for (index, extra) in [
                vec!["NVF_LEGACY_CARD_PLAIN"],
                vec!["NVF_LEGACY_CARD_PLAIN", "NVF_LEGACY_CARD_UNTEXTURED", "NVF_LEGACY_PLAIN_SURFACE"],
                vec!["DEBAND_DITHER", "VISIBILITY_RANGE_DITHER", "STANDARD_MATERIAL_BASE_COLOR_UV_B"],
                vec!["DISTANCE_FOG"],
                vec!["NVF_LEGACY_CARD_PLAIN"],
            ].into_iter().enumerate() {
                let mut defs = base.clone();
                defs.push("NVF_LEGACY_DISPLAY_COMPACT");
                if index < 3 { defs.extend(tone); }
                defs.extend(extra);
                let c = compiler.compile_view(shader, &defs, storage);
                let vertex_defs = if index == 2 { &["VISIBILITY_RANGE_DITHER"][..] } else { &[][..] };
                let vertex = compiler.compile_view("bevy_pbr/render/mesh.wesl", vertex_defs, storage);
                check_card_interface(&vertex, &original, &c, storage);
                for name in ["apply_pbr_lighting", "pbr_input_from_standard_material", "add_display", "soft_fade"] {
                    assert!(!has_fn(&c, name), "{name} in {defs:?}");
                }
                assert!(!binds(&c, 24) && !binds(&c, 20));
                assert_eq!(has_fn(&c, "falloff_opacity"), !defs.contains(&"NVF_LEGACY_CARD_PLAIN"));
                assert_eq!(has_fn(&c, "holes_alpha"), !defs.contains(&"NVF_LEGACY_CARD_PLAIN"));
                assert_eq!(has_fn(&c, "base_color_texel"), !defs.contains(&"NVF_LEGACY_CARD_UNTEXTURED"));
                if kind.ends_with("MULTIPLY") { assert!(!has_fn(&c, "apply_fog") && !has_fn(&c, "tone_mapping")); }
                let actual = spirv(&c, "fragment");
                if index == 0 {
                    eprintln!("E021 {kind} storage={storage} fragment SPIR-V words {words} -> {actual}");
                    assert!(actual < words, "{defs:?}");
                }
                #[cfg(feature = "legacy-gl-depth")]
                if !storage { e020_glsl(&c, "fragment", kind); }
            }
        }
    }
}

fn e024_grass_single_sample_mask_matches_depth_in_both_lighting_paths() {
    let mut compiler = Compiler::with_legacy_display_lighting();
    for classic in [false, true] {
        let mut defs = vec!["NVF_LEGACY_GRASS_MASK", "VISIBILITY_RANGE_DITHER", "MAY_DISCARD",
            "DEPTH_PREPASS", "VIEW_PROJECTION_PERSPECTIVE", "DISTANCE_FOG", "LEGACY_GL_PCF"];
        if classic {
            defs.extend(["NVF_LEGACY_WORLD_LIT", "NVF_LEGACY_GRASS", "NVF_LEGACY_NO_SPECULAR"]);
        }
        let shader = compiler.compile_view("nvforever/grass.wesl", &defs, false);
        #[cfg(feature = "legacy-gl-depth")]
        e020_glsl(&shader, "fragment", "grass-mask");
        assert!(has_fn(&shader, "visibility_range_dither"));
        let entry = shader.module.entry_points.iter().find(|e| e.name == "fragment").unwrap();
        // Inspect the actual lowered cutoff, not just a pair of identical CPU formulae.
        let cutoff = entry.function.named_expressions.iter()
            .find(|(_, name)| name.as_str() == "cutoff").expect("grass cutoff").0;
        assert!(!matches!(entry.function.expressions[*cutoff],
            naga::Expression::Math { fun: naga::MathFunction::Max, .. }));
    }
    // Old clamp could discard a fragment already written by prepass. Grass vertex
    // alpha after foot unpacking is 1, independently of the packed input.
    let mut mismatches = 0;
    for raw in [0.0_f32, 0.5 / 255.0, 0.01, 128.0 / 255.0] {
        for alpha in [0.0, 1.0 / 255.0, raw, 0.01, 1.0] {
            for visible in [false, true] {
                let depth = visible && alpha >= raw;
                let old = visible && alpha >= raw.max(0.01);
                mismatches += usize::from(depth && !old);
                if raw >= 0.01 { assert_eq!(depth, old); }
            }
        }
    }
    assert!(mismatches > 0);
}

fn e024_separate_land_preserves_interfaces_and_uses_the_shipped_lights_layout() {
    use naga::{AddressSpace, ShaderStage, TypeInner, back::spv};
    let mut compiler = Compiler::with_legacy_display_lighting();
    for (gl, storage, rgb) in [(true, false, false), (true, true, false), (true, true, true),
                               (false, true, false), (false, true, true)] {
        let vertex = compiler.compile_view("bevy_pbr/render/mesh.wesl", &[], storage);
        for normal in [true, false] {
            for lit in [false, true] {
                let mut defs = vec!["VIEW_PROJECTION_PERSPECTIVE", "DEPTH_PREPASS", "DISTANCE_FOG",
                    "VIEW_TRANSMISSION_TEXTURE", "NVF_LEGACY_FAST_FALLOFF", "TERRAIN_LAYER",
                    "PBR_SPECULAR_TEXTURES_SUPPORTED", "TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE"];
                if gl { defs.push("LEGACY_GL_PCF"); }
                if rgb { defs.push("NVF_LEGACY_CPU_LIGHT_RGB"); }
                if normal { defs.push("STANDARD_MATERIAL_NORMAL_MAP"); }
                if lit { defs.push("NVF_LEGACY_WORLD_LIT"); }
                let shader = compiler.compile_view("nvf_assets/nif_material.wesl", &defs, storage);
                assert_eq!(has_fn(&shader, "shade_world"), lit);
                assert_eq!(has_fn(&shader, "apply_pbr_lighting"), !lit);
                assert!(has_fn(&shader, "holes_alpha") && has_fn(&shader, "falloff_opacity"));
                assert!(binds(&shader, 1));
                assert_eq!(binds(&shader, 53), lit && rgb && storage);
                check_varyings(&vertex, &shader, false);
                for (compiled, stage) in [(&vertex, ShaderStage::Vertex), (&shader, ShaderStage::Fragment)] {
                    let m = &compiled.module;
                    let (i, entry) = m.entry_points.iter().enumerate().find(|(_, e)| e.stage == stage).unwrap();
                    let usage = compiled.info.get_entry_point(i);
                    let mut resources = [0; 4];
                    let mut lights = false;
                    for (handle, var) in m.global_variables.iter() {
                        let Some(binding) = &var.binding else { continue };
                        if usage[handle].is_empty() { continue; }
                        assert!(binding.group < 4);
                        if binding.group == 0 && binding.binding == 1 {
                            let TypeInner::Struct { members, span } = &m.types[var.ty].inner else { panic!("Lights") };
                            lights = true;
                            assert_eq!(*span, 8016);
                            assert_eq!(members[8..].iter().map(|m| m.offset).collect::<Vec<_>>(), [4064, 4576, 4736, 4752]);
                        }
                        match var.space {
                            AddressSpace::Uniform => {
                                resources[0] += 1;
                                if let TypeInner::Struct { span, .. } = &m.types[var.ty].inner {
                                    assert!(*span <= 16384, "{binding:?} occupies {span} bytes");
                                }
                            }
                            AddressSpace::Storage { .. } => resources[1] += 1,
                            AddressSpace::Handle => match m.types[var.ty].inner {
                                TypeInner::Image { .. } => resources[2] += 1,
                                TypeInner::Sampler { .. } => resources[3] += 1,
                                _ => panic!("unexpected resource at {binding:?}"),
                            },
                            _ => panic!("unexpected address space at {binding:?}"),
                        }
                    }
                    assert!(lights || stage == ShaderStage::Vertex);
                    let limits = [12, if storage { 8 } else { 0 }, 16, 16];
                    assert!(resources.iter().zip(limits).all(|(&n, max)| n <= max), "{stage:?} {resources:?}");
                    let words = spv::write_vec(m, &compiled.info, &spv::Options::default(),
                        Some(&spv::PipelineOptions { shader_stage: stage, entry_point: entry.name.clone() })).unwrap();
                    if std::env::var_os("NVF_LEGACY_GLSLANG").is_some() {
                        use std::{io::Write, process::{Command, Stdio}};
                        let mut check = Command::new("spirv-val").arg("-").stdin(Stdio::piped())
                            .spawn().expect("spirv-tools with glslang-tools");
                        let bytes: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
                        check.stdin.take().unwrap().write_all(&bytes).unwrap();
                        assert!(check.wait().unwrap().success(), "{stage:?} {defs:?}");
                    }
                }
                #[cfg(feature = "legacy-gl-depth")]
                if gl { e020_glsl(&shader, "fragment", "separate-land"); }
            }
        }
    }
}


// Keep this independent test as well as invoking its body from the exact
// existing package-workflow test. No YAML changes are needed.
#[test]
fn e025_premultiplied_compiles_in_linear() {
    e025_premultiplied_shader_matrix();
}

fn e025_premultiplied_shader_matrix() {
    use naga::{ShaderStage, TypeInner, back::spv};
    let mut compiler = Compiler::with_legacy_display_lighting();
    for (gl, storage, rgb) in [(true, false, false), (true, true, true), (false, true, false), (false, true, true)] {
        for normal in [false, true] {
            for tone in [false, true] {
                let mut defs = vec!["VIEW_PROJECTION_PERSPECTIVE", "DEPTH_PREPASS", "DISTANCE_FOG",
                    "VIEW_TRANSMISSION_TEXTURE", "PREMULTIPLY_ALPHA", "BLEND_PREMULTIPLIED_ALPHA",
                    "PBR_SPECULAR_TEXTURES_SUPPORTED", "VISIBILITY_RANGE_DITHER"];
                if gl { defs.push("LEGACY_GL_PCF"); }
                if rgb { defs.push("NVF_LEGACY_CPU_LIGHT_RGB"); }
                if normal { defs.push("STANDARD_MATERIAL_NORMAL_MAP"); }
                if tone { defs.extend(["TONEMAP_IN_SHADER", "TONEMAP_METHOD_TONY_MC_MAPFACE", "DEBAND_DITHER"]); }
                let vertex = compiler.compile_view("bevy_pbr/render/mesh.wesl", &["VISIBILITY_RANGE_DITHER"], storage);
                for lit in [false, true] {
                    let mut selected = defs.clone();
                    if lit { selected.extend(["NVF_LEGACY_WORLD_LIT", "NVF_LEGACY_PREMUL_LIT"]); }
                    let shader = compiler.compile_view("nvf_assets/nif_material.wesl", &selected, storage);
                    assert_eq!(has_fn(&shader, "shade_world"), lit);
                    assert_eq!(has_fn(&shader, "apply_pbr_lighting"), !lit);
                    assert!(has_fn(&shader, "holes_alpha") && has_fn(&shader, "falloff_opacity"));
                    check_varyings(&vertex, &shader, false);
                    let (_, lights) = shader.module.global_variables.iter().find(|(_, var)|
                        var.binding.as_ref().is_some_and(|b| b.group == 0 && b.binding == 1)).expect("Lights");
                    let TypeInner::Struct { span, .. } = &shader.module.types[lights.ty].inner else { panic!("Lights") };
                    assert_eq!(*span, 8016);
                    for (compiled, stage, entry) in [(&vertex, ShaderStage::Vertex, "vertex"), (&shader, ShaderStage::Fragment, "fragment")] {
                        spv::write_vec(&compiled.module, &compiled.info, &spv::Options::default(),
                            Some(&spv::PipelineOptions { shader_stage: stage, entry_point: entry.into() }))
                            .expect("E025 Linear SPIR-V");
                    }
                    #[cfg(feature = "legacy-gl-depth")]
                    if gl { e020_glsl(&shader, "fragment", "e025-premultiplied"); }
                }
            }
        }
    }
}

#[test]
fn e025_premultiplied_composition_preserves_reflection_at_zero_alpha() {
    // Algebraic contract; rendered pixels still need hardware comparison.
    let blend = |base: f32, reflection: f32, mask: f32, alpha: f32, dst: f32| {
        let src = base * alpha + reflection * mask;
        src + (1.0 - alpha) * dst
    };
    for alpha in [0.0, 0.5, 1.0] {
        for reflection in [0.0, 0.2] {
            for mask in [0.0, 0.5, 1.0] {
                let actual = blend(0.4, reflection, mask, alpha, 0.1);
                let expected = 0.1 + 0.3 * alpha + reflection * mask;
                assert!((actual - expected).abs() < 1e-6);
            }
        }
    }
}
