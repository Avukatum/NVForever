//! GL-009: CPU shader compiler regression tests. No game data or GPU required.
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
