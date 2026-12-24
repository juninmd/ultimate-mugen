struct Glow {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_glow(@location(0) position: vec3<f32>, @location(1) color: vec4<f32>) -> Glow {
    var out: Glow;
    out.clip = view.proj * vec4<f32>(position, 1.0);
    out.color = color;
    return out;
}

@fragment
fn fs_glow(v: Glow) -> @location(0) vec4<f32> {
    return v.color;
}
