// Legacy GL-006: depth-independent subset of imagespace_blur.wesl.
// Keep Grade in sync with ImageSpaceGrade. No depth values are fabricated.
// Only the ordinary Gaussian screen blur runs here.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

// The grade pass's uniform (imagespace.wesl); the blur radius, the sharp depth and the
// depth of field are read here.
struct Grade {
    tint: vec4<f32>,
    fade: vec4<f32>,
    radial: vec4<f32>,
    radial2: vec4<f32>,
    saturation: f32,
    contrast: f32,
    contrast_avg_lum: f32,
    brightness: f32,
    blur: f32,
    time: f32,
    sharp: f32,
    vats: vec4<f32>,
    // VATS mode: the grade's colour, what a picture's lightness is multiplied by.
    vats_tint: vec4<f32>,
    // Depth of field: strength, distance, range, the target's distance (< 0: the screen
    // centre's); use target, flags, the camera's near plane (imagespace.rs).
    dof: vec4<f32>,
    dof_mode: vec4<f32>,
    // Motion blur: the exposure in frames (0: none), the sharp depth of the player's own
    // body, the longest smear (a part of the screen height); this frame's clip space to
    // the last one's (imagespace.rs).
    motion: vec4<f32>,
    reproject: mat4x4<f32>,
    // Photo mode: warmth, vignette, film grain, letterbox aspect (imagespace.rs).
    photo: vec4<f32>,
    // Photo mode's lens blur (bokeh.rs): the aperture (0: off), the focus (game units),
    // the largest disc (a part of the screen height).
    bokeh: vec4<f32>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> grade: Grade;
// A blur radius of 1 reaches this part of the screen height to each side [hypothesis:
// the wiki gives 0 as none and 7 as the most; image-modifiers.md §5].
const REACH_PER_RADIUS: f32 = 1.0 / 270.0;
const MAX_PAIRS: i32 = 48;

// A Gaussian blur of `radius` (blur radius units) along `dir`; `centre` is the point's
// own value.
fn gauss(uv: vec2<f32>, dir: vec2<f32>, radius: f32, centre: vec4<f32>) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(screen));
    // The reach is two standard deviations of the Gaussian.
    let sigma = 0.5 * radius * dims.y * REACH_PER_RADIUS;
    if sigma < 0.25 {
        return centre;
    }
    let k = -0.5 / (sigma * sigma);
    let pairs = min(i32(ceil(1.25 * sigma)), MAX_PAIRS);
    var acc = centre.rgb;
    var total = 1.0;
    // Pixels 1 and 2, 3 and 4, ... to each side, each pair read as one filtered sample
    // between them.
    for (var p = 0; p < pairs; p++) {
        let a = f32(2 * p + 1);
        let wa = exp(k * a * a);
        let wb = exp(k * (a + 1.0) * (a + 1.0));
        let w = wa + wb;
        let off = dir * ((a * wa + (a + 1.0) * wb) / w) / dims;
        acc += w * (textureSampleLevel(screen, screen_sampler, uv + off, 0.0).rgb + textureSampleLevel(screen, screen_sampler, uv - off, 0.0).rgb);
        total += 2.0 * w;
    }
    return vec4(acc / total, centre.a);
}

@fragment
fn blur_across(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return gauss(in.uv, vec2(1.0, 0.0), grade.blur, textureSampleLevel(screen, screen_sampler, in.uv, 0.0));
}

@fragment
fn blur_down(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return gauss(in.uv, vec2(0.0, 1.0), grade.blur, textureSampleLevel(screen, screen_sampler, in.uv, 0.0));
}
