// Clean-room Legacy direct-light kernel; docs/spec-notes/legacy-lit.md.
// Independent of PbrInput, StandardMaterial, shadow maps and view bindings.
// The present adapter derives the material parameters once per fragment.
const LEGACY_PI: f32 = 3.14159265;

struct LitInput {
    normal: vec3<f32>,
    eye_direction: vec3<f32>,
    strength: vec3<f32>,
    gloss: f32,
    normalization: f32,
    colour_scale: f32,
}

struct LightPair {
    highlight: vec3<f32>,
    diffuse: vec3<f32>,
}

fn prepare_lit(normal: vec3<f32>, eye_direction: vec3<f32>, strength: vec3<f32>, r: f32, exposure: f32, lobe: vec3<f32>) -> LitInput {
    // Only use the CPU's source exponent if the actual effective roughness agrees.
    // Procedural materials, texture overrides and script paths not carrying it fall back.
    if lobe.y > 0.0 && r == lobe.z {
        return LitInput(normal, eye_direction, strength, lobe.x, lobe.y, exposure / LEGACY_PI);
    }
    let r2 = r * r;
    let exponent = clamp(2.0 / max(r2 * r2, 1e-5) - 2.0, 0.0, 512.0);
    return LitInput(normal, eye_direction, strength, max(exponent, 0.0001), (exponent + 2.0) / (8.0 * LEGACY_PI), exposure / LEGACY_PI);
}

// Punctual and directional lights share the same N.L, direction, colour and attenuation.
// The diffuse sum is in display values, the highlight in linear values (E018 candidate).
// The caller applies signed diffuse and the established specular shadow rule separately.
fn evaluate_light(input: LitInput, L: vec3<f32>, colour: vec3<f32>, attenuation: f32) -> LightPair {
    let ndotl = saturate(dot(input.normal, L));
    let diffuse = colour * (attenuation * ndotl * input.colour_scale);
    if ndotl == 0.0 || all(input.strength == vec3(0.0)) || attenuation <= 0.0 {
        return LightPair(vec3(0.0), diffuse);
    }
    let h = L + input.eye_direction;
    let h2 = dot(h, h);
    let ndoth = saturate(dot(input.normal, h * inverseSqrt(max(h2, 1e-8))));
    let lobe = pow(ndoth, input.gloss) * input.normalization;
    let k = max(input.colour_scale, 1e-8);
    let linear_colour = pow(max(colour * k, vec3(0.0)), vec3(2.2)) / k;
    let highlight = input.strength * (lobe * ndotl * attenuation) * linear_colour;
    return LightPair(highlight, diffuse);
}
