//! GL-009: CPU shader compiler regression tests. No game data or GPU required.
mod support;

use naga::{
    back::{glsl, spv},
    proc::{BoundsCheckPolicies, BoundsCheckPolicy},
    valid::{Capabilities, ValidationFlags, Validator},
    ShaderStage,
};

fn translate(
    wgsl: &str,
    version: glsl::Version,
    policy: BoundsCheckPolicy,
) -> Result<(String, glsl::ReflectionInfo), glsl::Error> {
    let module = naga::front::wgsl::parse_str(wgsl).expect("valid WGSL");
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .expect("valid depth access");
    // The SPIR-V backend must still accept the original depth type and access.
    spv::write_vec(
        &module,
        &info,
        &spv::Options::default(),
        Some(&spv::PipelineOptions {
            shader_stage: ShaderStage::Fragment,
            entry_point: "fs".into(),
        }),
    )
    .expect("Vulkan shader translation");
    let mut source = String::new();
    let options = glsl::Options {
        version,
        ..Default::default()
    };
    let pipeline = glsl::PipelineOptions {
        shader_stage: ShaderStage::Fragment,
        entry_point: "fs".into(),
        multiview: None,
    };
    let reflection = glsl::Writer::new(
        &mut source,
        &module,
        &info,
        &options,
        &pipeline,
        BoundsCheckPolicies {
            image_load: policy,
            ..Default::default()
        },
    )?
    .write()?;
    Ok((source, reflection))
}

fn validate_glsl(source: &str, name: &str) {
    // CI enables this additional GLSL syntax/type check. Still not a GPU test.
    if std::env::var_os("NVF_LEGACY_GLSLANG").is_none() {
        return;
    }
    let path = std::env::temp_dir().join(format!(
        "nvf-legacy-gl009-{}-{name}.frag",
        std::process::id()
    ));
    std::fs::write(&path, source).expect("write generated GLSL");
    let result = std::process::Command::new("glslangValidator")
        .arg("-S")
        .arg("frag")
        .arg(&path)
        .output()
        .expect("run glslangValidator");
    let _ = std::fs::remove_file(path);
    assert!(
        result.status.success(),
        "{}\n{}\n{source}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

const RAW: &str = r#"
@group(0) @binding(0) var depth_tex: texture_depth_2d;
fn read_depth(p: vec2<i32>) -> f32 {
    return textureLoad(depth_tex, p, 0);
}
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(read_depth(vec2<i32>(p.xy)));
}
"#;

const ARRAY: &str = r#"
@group(0) @binding(0) var depth_tex: texture_depth_2d_array;
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(depth_tex, vec2<i32>(p.xy), 0, 0));
}
"#;

const MSAA: &str = r#"
@group(0) @binding(0) var depth_tex: texture_depth_multisampled_2d;
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(depth_tex, vec2<i32>(p.xy), 0));
}
"#;

const COMPARE: &str = r#"
@group(0) @binding(0) var depth_tex: texture_depth_2d;
@group(0) @binding(1) var shadow_sampler: sampler_comparison;
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSampleCompareLevel(depth_tex, shadow_sampler, p.xy, 0.5));
}
"#;

const MIXED: &str = r#"
@group(0) @binding(0) var depth_tex: texture_depth_2d;
@group(0) @binding(1) var shadow_sampler: sampler_comparison;
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let raw = textureLoad(depth_tex, vec2<i32>(p.xy), 0);
    let shadow = textureSampleCompareLevel(depth_tex, shadow_sampler, p.xy, 0.5);
    return vec4<f32>(raw + shadow);
}
"#;

#[test]
fn raw_depth_uses_real_scalar_fetch_without_comparison_sampler() {
    for (name, wgsl, sampler, count) in [
        ("raw", RAW, "sampler2D ", "textureQueryLevels"),
        ("array", ARRAY, "sampler2DArray ", "textureQueryLevels"),
        ("msaa", MSAA, "sampler2DMS ", "textureSamples"),
    ] {
        for (policy, suffix) in [
            (BoundsCheckPolicy::ReadZeroSkipWrite, "checked"),
            (BoundsCheckPolicy::Unchecked, "unchecked"),
        ] {
            let (source, reflection) = translate(wgsl, glsl::Version::Desktop(450), policy)
                .expect("desktop GLSL accepts raw-only depth");
            assert!(source.contains(sampler), "{source}");
            assert!(!source.contains("Shadow"), "{source}");
            assert!(source.contains("texelFetch(") && source.contains(").r"), "{source}");
            if policy == BoundsCheckPolicy::ReadZeroSkipWrite {
                assert!(source.contains(count) && source.contains(": 0.0)"), "{source}");
                assert!(source.contains("lessThan(uvec"), "{source}");
            }
            assert_eq!(reflection.texture_mapping.len(), 1);
            assert!(reflection.texture_mapping.values().all(|m| m.sampler.is_none()));
            validate_glsl(&source, &format!("{name}-{suffix}"));
        }
    }
}

#[test]
fn comparison_sampler_and_unsupported_paths_remain_explicit() {
    let (source, reflection) = translate(
        COMPARE,
        glsl::Version::Desktop(450),
        BoundsCheckPolicy::ReadZeroSkipWrite,
    )
    .expect("comparison depth remains supported");
    assert!(source.contains("sampler2DShadow "), "{source}");
    assert!(reflection.texture_mapping.values().any(|m| m.sampler.is_some()));
    validate_glsl(&source, "comparison");
    for (wgsl, version, policy) in [
        (MIXED, glsl::Version::Desktop(450), BoundsCheckPolicy::ReadZeroSkipWrite),
        (RAW, glsl::Version::Desktop(450), BoundsCheckPolicy::Restrict),
        (RAW, glsl::Version::new_gles(310), BoundsCheckPolicy::Unchecked),
    ] {
        assert!(
            translate(wgsl, version, policy).is_err(),
            "unsupported binding/policy must not silently produce fake depth"
        );
    }
}


// LR-001: compose the real Modern soft-fade function with and without its
// compile-time opt-in. The Legacy material additionally bypasses this function.
#[test]
fn lr001_production_fade_has_no_depth_or_near_math_without_opt_in() {
    let mut compiler = support::Compiler::with_ambient_occlusion_hook();
    let name = "nvf_assets/lr001_intersection_fixture.wesl";
    compiler.register(name, r#"
import nvf_assets::nif_material::soft_fade;
@fragment fn fs(
    @builtin(position) frag: vec4<f32>,
    @location(0) world: vec3<f32>,
) -> @location(0) vec4<f32> {
    return vec4<f32>(soft_fade(frag, world, 160.0));
}
"#.to_string());

    for (mode, def, has_fade) in [
        ("modern", "NVF_SOFT_FADE", true),
        ("legacy", "NVF_LEGACY_NO_FADE", false),
    ] {
        let compiled = compiler.compile(name, &[def, "DEPTH_PREPASS", "VIEW_PROJECTION_PERSPECTIVE"]);
        spv::write_vec(
            &compiled.module, &compiled.info, &spv::Options::default(),
            Some(&spv::PipelineOptions {
                shader_stage: ShaderStage::Fragment,
                entry_point: "fs".into(),
            }),
        ).expect("intersection SPIR-V");
        let mut source = String::new();
        let options = glsl::Options {
            version: glsl::Version::Desktop(450), ..Default::default()
        };
        let pipeline = glsl::PipelineOptions {
            shader_stage: ShaderStage::Fragment,
            entry_point: "fs".into(),
            multiview: None,
        };
        let reflection = glsl::Writer::new(
            &mut source, &compiled.module, &compiled.info, &options, &pipeline,
            BoundsCheckPolicies {
                image_load: BoundsCheckPolicy::ReadZeroSkipWrite, ..Default::default()
            },
        ).expect("intersection desktop GLSL writer").write().expect("intersection desktop GLSL");
        for operation in ["texelFetch(", "dFdx(", "dFdy(", "smoothstep(", "length("] {
            assert_eq!(source.contains(operation), has_fade, "{mode}: {operation}: {source}");
        }
        assert_eq!(!reflection.texture_mapping.is_empty(), has_fade, "{mode}");
        assert!(!source.contains("sampler2DShadow"), "{mode}: {source}");
        validate_glsl(&source, &format!("lr001-{mode}"));
    }
}

#[test]
fn invariant_position_is_emitted_only_for_glsl_output() {
    // Shared WGSL vertex/fragment IO marks position invariant. Desktop GLSL
    // must keep gl_Position invariant, but gl_FragCoord is a read-only input.
    let fragment = r#"
@fragment fn fs(@builtin(position) @invariant p: vec4<f32>) -> @location(0) vec4<f32> {
    return p;
}
"#;
    let (source, _) = translate(fragment, glsl::Version::Desktop(450), BoundsCheckPolicy::Unchecked)
        .expect("invariant fragment position");
    assert!(!source.contains("invariant gl_FragCoord"), "{source}");
    assert!(source.contains("gl_FragCoord"), "{source}");
    validate_glsl(&source, "invariant-input");
    let vertex = r#"
@vertex fn vs(@location(0) p: vec3<f32>) -> @builtin(position) @invariant vec4<f32> {
    return vec4<f32>(p, 1.0);
}
"#;
    let module = naga::front::wgsl::parse_str(vertex).expect("vertex WGSL");
    let info = Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&module).expect("vertex validation");
    let mut source = String::new();
    glsl::Writer::new(&mut source, &module, &info,
        &glsl::Options { version: glsl::Version::Desktop(450), ..Default::default() },
        &glsl::PipelineOptions { shader_stage: ShaderStage::Vertex, entry_point: "vs".into(), multiview: None },
        BoundsCheckPolicies::default()).expect("vertex writer").write().expect("vertex GLSL");
    assert!(source.contains("invariant gl_Position;"), "{source}");
}
