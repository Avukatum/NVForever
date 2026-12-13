// E020 / LR-005. Clean-room ordinary world lighting, based on the project's
// original-game observations and existing display-light convention. No PbrInput,
// LightingInput, GGX, IBL, transmission, ambient BRDF or per-light PBR fallback.
// Exceptional material/view/light families are selected on the CPU.
import package::render::{mesh_view_bindings as vb, mesh_view_types as mt, clustered_forward as clusters, shadows};
import package::render::mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT;
@if(CONTACT_SHADOWS && DEPTH_PREPASS) import package::render::pbr_functions::calculate_contact_shadow;
@if(NVF_AMBIENT_OCCLUSION) import nvforever::ssao_lighting::{nvf_ambient_visibility, nvf_ao_multibounce_display, nvf_lamp_visibility, nvf_shadowed_lamp_visibility, nvf_specular_visibility};
@if(NVF_SUN_VISIBILITY) import nvforever::sun_visibility::{nvf_sun_visibility_parts, nvf_sun_debug_mode, nvf_sun_debug_value};

const PI: f32 = 3.14159265;

struct LegacySurface {
    position: vec4<f32>,
    fragment: vec2<f32>,
    geometric_normal: vec3<f32>,
    normal: vec3<f32>,
    eye: vec3<f32>,
    base: vec4<f32>,
    emission: vec4<f32>,
    reflectance: vec3<f32>,
    roughness: f32,
    authored_lobe: vec3<f32>,
    occlusion: vec3<f32>,
    flags: u32,
    orthographic: bool,
    directional_shadow: f32,
};

fn display_encode(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3(0.0));
    return select(1.055 * pow(x, vec3(1.0 / 2.4)) - 0.055, x * 12.92, x <= vec3(0.0031308));
}
fn display_decode(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3(0.0));
    return select(pow((x + 0.055) / 1.055, vec3(2.4)), x / 12.92, x <= vec3(0.04045));
}

fn shade_world(s: LegacySurface) -> vec4<f32> {
    let exposure = vb::view.exposure;
    let scale = exposure / PI;
    let base_display = display_encode(s.base.rgb);
    let strength = 0.16 * s.reflectance * s.reflectance;
    let has_specular = any(strength > vec3(0.0));
    // Original NIF exponent and normalization are already provided by the CPU.
    // Non-NIF/procedural compatible material callers without source gloss retain
    // a one-time conversion from their effective roughness, not one per light.
    var gloss = s.authored_lobe.x;
    var norm = s.authored_lobe.y;
    if norm <= 0.0 || s.roughness != s.authored_lobe.z {
        let r2 = s.roughness * s.roughness;
        let n = clamp(2.0 / max(r2 * r2, 1e-5) - 2.0, 0.0, 512.0);
        gloss = max(n, 0.0001);
        norm = (n + 2.0) / (8.0 * PI);
    }
    // Factor the view-dependent part of the display-to-highlight transform out of both loops.
    let spec_strength = strength * (norm * exposure * pow(max(scale, 1e-8), 1.2));
    let view_z = dot(vec4(vb::view.view_from_world[0].z, vb::view.view_from_world[1].z,
        vb::view.view_from_world[2].z, vb::view.view_from_world[3].z), s.position);
    let cluster = clusters::view_fragment_cluster_index(s.fragment, view_z, s.orthographic);
    let ranges = clusters::unpack_clusterable_object_index_ranges(cluster);
    let receives = (s.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u;
    var diffuse = vec3(0.0);
    var highlight = vec3(0.0);
    @if(NVF_AMBIENT_OCCLUSION) let ao = nvf_ambient_visibility(s.fragment, -view_z);
    @if(NVF_AMBIENT_OCCLUSION) let lamp_ao = nvf_ao_multibounce_display(nvf_lamp_visibility(ao), s.base.rgb);
    @if(NVF_AMBIENT_OCCLUSION) let shadowed_ao = nvf_shadowed_lamp_visibility(lamp_ao);
    @if(NVF_AMBIENT_OCCLUSION) let spec_ao = nvf_specular_visibility(ao, max(dot(s.normal, s.eye), 0.0001), pow(clamp(s.roughness, 0.089, 1.0), 2.0));
    @if(NVF_AMBIENT_OCCLUSION) let shadowed_spec_ao = nvf_shadowed_lamp_visibility(vec3(spec_ao)).x;

    // One traversal for point and spot lights. The only difference is the
    // authored cone and its shadow map. Distance, direction and N.L are shared.
    for (var index = ranges.first_point_light_index_offset; index < ranges.first_rect_light_index_offset; index += 1u) {
        let id = clusters::get_clusterable_object_id(index);
        let light = &vb::clustered_lights.data[id];
        let delta = (*light).position_radius.xyz - s.position.xyz;
        let d2 = dot(delta, delta);
        let range = d2 * (*light).color_inverse_square_range.w;
        let raw_nl = dot(s.normal, delta);
        if range >= 1.0 || raw_nl <= 0.0 { continue; }
        let inverse_distance = inverseSqrt(max(d2, 0.0001));
        let L = delta * inverse_distance;
        let ndotl = saturate(raw_nl * inverse_distance);
        // Match the production display-light patch (GAME_ATTENUATION), not Bevy inverse square.
        var attenuation = saturate(1.0 - range);
        let spot = index >= ranges.first_spot_light_index_offset;
        if spot {
            var dir = vec3((*light).light_custom_data.x, 0.0, (*light).light_custom_data.y);
            dir.y = sqrt(max(0.0, 1.0 - dir.x * dir.x - dir.z * dir.z));
            if ((*light).flags & mt::POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u { dir.y = -dir.y; }
            let cone = saturate(dot(-dir, delta * inverseSqrt(max(d2, 1e-20))) * (*light).light_custom_data.z + (*light).light_custom_data.w);
            attenuation *= cone * cone;
        }
        if attenuation <= 0.0 { continue; }
        let casts = receives && ((*light).flags & mt::POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u;
        var shadow = 1.0;
        if casts {
            if spot {
                shadow = shadows::nvf_fetch_spot_shadow_weighed(id, s.position, s.geometric_normal, (*light).shadow_map_near_z, s.fragment);
            } else {
                shadow = shadows::nvf_fetch_point_shadow_weighed(id, s.position, s.geometric_normal, s.fragment);
            }
        }
        @if(CONTACT_SHADOWS && DEPTH_PREPASS)
        if receives && vb::contact_shadows_settings.linear_steps > 0u
            && shadow > shadows::nvf_shadow_floor(id)
            && ((*light).flags & mt::POINT_LIGHT_FLAGS_CONTACT_SHADOWS_ENABLED_BIT) != 0u {
            shadow = mix(shadows::nvf_shadow_floor(id), shadow,
                calculate_contact_shadow(s.position.xyz, s.fragment, L, vb::contact_shadows_settings.linear_steps));
        }
        if shadow == 0.0 { continue; }
        let colour = (*light).color_inverse_square_range.rgb;
        let weight = attenuation * ndotl;
        @if(NVF_AMBIENT_OCCLUSION) let fade = select(0.0, shadows::nvf_shadow_fade(id), casts);
        @if(NVF_AMBIENT_OCCLUSION) let diffuse_ao = mix(lamp_ao, shadowed_ao, fade);
        @else let diffuse_ao = vec3(1.0);
        diffuse += colour * (weight * shadow * scale) * diffuse_ao;
        if has_specular && shadow > 0.0 {
            let h = L + s.eye;
            let nh = saturate(dot(s.normal, h) * inverseSqrt(max(dot(h, h), 1e-8)));
            @if(NVF_AMBIENT_OCCLUSION) let spec_visibility = mix(spec_ao, shadowed_spec_ao, fade);
            @else let spec_visibility = 1.0;
            highlight += pow(max(colour, vec3(0.0)), vec3(2.2))
                * (pow(nh, gloss) * weight * shadow * spec_visibility);
        }
    }

    @if(NVF_SUN_VISIBILITY) var sun_debug = 1.0;
    for (var i = 0u; i < vb::lights.n_directional_lights; i += 1u) {
        let light = &vb::lights.directional_lights[i];
        let L = (*light).direction_to_light;
        let ndotl = saturate(dot(s.normal, L));
        @if(!NVF_SUN_VISIBILITY) if ndotl <= 0.0 { continue; }
        @if(NVF_SUN_VISIBILITY) if ndotl <= 0.0 && nvf_sun_debug_mode() == 0u { continue; }
        var shadow = 1.0;
        if receives && ((*light).flags & mt::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            shadow = shadows::fetch_directional_shadow(i, s.position, s.geometric_normal, view_z, s.fragment) * s.directional_shadow;
        }
        @if(CONTACT_SHADOWS && DEPTH_PREPASS)
        if receives && shadow > 0.0 && vb::contact_shadows_settings.linear_steps > 0u
            && ((*light).flags & mt::DIRECTIONAL_LIGHT_FLAGS_CONTACT_SHADOWS_ENABLED_BIT) != 0u {
            shadow *= calculate_contact_shadow(s.position.xyz, s.fragment, L, vb::contact_shadows_settings.linear_steps);
        }
        @if(NVF_SUN_VISIBILITY)
        if ((*light).flags & mt::DIRECTIONAL_LIGHT_FLAGS_NVF_OUTDOOR_SUN_BIT) != 0u {
            let parts = nvf_sun_visibility_parts(s.position.xyz, L, shadow, view_z);
            sun_debug = nvf_sun_debug_value(parts);
            shadow = parts.w;
        }
        if shadow == 0.0 { continue; }
        let colour = (*light).color.rgb;
        diffuse += colour * (ndotl * shadow * scale);
        if has_specular && shadow > 0.0 {
            let h = L + s.eye;
            let nh = saturate(dot(s.normal, h) * inverseSqrt(max(dot(h,h), 1e-8)));
            highlight += pow(max(colour, vec3(0.0)), vec3(2.2)) * (pow(nh, gloss) * ndotl * shadow);
        }
    }
    var ambient = vb::lights.ambient_color.rgb * exposure * s.occlusion;
    @if(NVF_AMBIENT_OCCLUSION) ambient *= nvf_ao_multibounce_display(ao, s.base.rgb);
    // Display-space original diffuse convention; no BRDF ambient term to
    // add and later subtract. Emission and original NIF cube map are composed
    // by the common NIF surface stage and fog/tonemap is still applied once.
    let lit = display_decode(min(base_display * max(ambient + diffuse, vec3(0.0)), vec3(1.0)));
    let emitted = s.emission.rgb * s.base.a * mix(1.0, exposure, s.emission.a);
    var result = vec4(max(lit + highlight * spec_strength + emitted, vec3(0.0)), s.base.a);
    @if(NVF_SUN_VISIBILITY) if nvf_sun_debug_mode() != 0u { result = vec4(vec3(sun_debug), result.a); }
    @if(CLUSTERED_FORWARD_DEBUG_Z_SLICES || CLUSTERED_FORWARD_DEBUG_CLUSTER_COMPLEXITY || CLUSTERED_FORWARD_DEBUG_CLUSTER_COHERENCY)
    result = clusters::cluster_debug_visualization(result, view_z, s.orthographic, ranges, cluster);
    return result;
}
