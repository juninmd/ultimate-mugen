struct View {
    proj: mat4x4<f32>,
    unproj: mat4x4<f32>,
    sun_proj: mat4x4<f32>,
    eye: vec4<f32>,
    sun: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

const SUN_LIGHT = vec3<f32>(0.859, 0.654, 0.438);
const SKY_LIGHT = vec3<f32>(0.477, 0.331, 0.264);
const GROUND_LIGHT = vec3<f32>(0.024, 0.116, 0.133);

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3<f32>(2.2));
}

fn to_screen(c: vec3<f32>) -> vec4<f32> {
    let safe = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(select(1.055 * pow(safe, vec3<f32>(1.0 / 2.4)) - 0.055, safe * 12.92, safe <= vec3<f32>(0.0031308)), 1.0);
}

fn scenery(c: vec3<f32>) -> vec4<f32> {
    return to_screen(c * view.params.z);
}

fn ambient(normal: vec3<f32>) -> vec3<f32> {
    return mix(GROUND_LIGHT, SKY_LIGHT, normal.y * 0.5 + 0.5);
}

fn sunlit(place: vec3<f32>, normal: vec3<f32>) -> f32 {
    if (view.sun.w < 0.5) {
        return 1.0;
    }
    let clip = view.sun_proj * vec4<f32>(place + normal * 0.03, 1.0);
    let uv = clip.xy * vec2<f32>(0.5, -0.5) + 0.5;
    if (any(uv < vec2<f32>(0.005)) || any(uv > vec2<f32>(0.995))) {
        return 1.0;
    }
    let depth = clip.z - 0.0012;
    let texel = view.params.y;
    var sum = 0.0;
    sum += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2<f32>(-0.7, -0.7) * texel, depth);
    sum += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2<f32>(0.7, -0.7) * texel, depth);
    sum += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2<f32>(-0.7, 0.7) * texel, depth);
    sum += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2<f32>(0.7, 0.7) * texel, depth);
    return sum * 0.25;
}
