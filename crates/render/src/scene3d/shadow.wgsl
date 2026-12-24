struct Body {
    rim: vec4<f32>,
    outline: vec4<f32>,
    joints: array<mat4x4<f32>, 128>,
};

struct View {
    proj: mat4x4<f32>,
    unproj: mat4x4<f32>,
    sun_proj: mat4x4<f32>,
    eye: vec4<f32>,
    sun: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var<uniform> body: Body;

@vertex
fn vs_shadow(@location(0) position: vec3<f32>, @location(3) joints: vec4<u32>, @location(4) weights: vec4<f32>) -> @builtin(position) vec4<f32> {
    let m = body.joints[joints.x] * weights.x + body.joints[joints.y] * weights.y
        + body.joints[joints.z] * weights.z + body.joints[joints.w] * weights.w;
    return view.sun_proj * (m * vec4<f32>(position, 1.0));
}
