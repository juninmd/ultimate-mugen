struct Body {
    rim: vec4<f32>,
    outline: vec4<f32>,
    joints: array<mat4x4<f32>, 128>,
};

@group(1) @binding(0) var<uniform> body: Body;
@group(2) @binding(0) var paint: texture_2d<f32>;
@group(2) @binding(1) var paint_sampler: sampler;

struct Input {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) joints: vec4<u32>,
    @location(4) weights: vec4<f32>,
    @location(5) uv: vec2<f32>,
};

struct Lit {
    @builtin(position) clip: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) uv: vec2<f32>,
};

struct Skinned {
    place: vec3<f32>,
    normal: vec3<f32>,
};

fn skin(v: Input) -> Skinned {
    let m = body.joints[v.joints.x] * v.weights.x + body.joints[v.joints.y] * v.weights.y
        + body.joints[v.joints.z] * v.weights.z + body.joints[v.joints.w] * v.weights.w;
    var out: Skinned;
    out.place = (m * vec4<f32>(v.position, 1.0)).xyz;
    out.normal = normalize((m * vec4<f32>(v.normal.xyz, 0.0)).xyz);
    return out;
}

@vertex
fn vs_mesh(v: Input) -> Lit {
    let s = skin(v);
    var out: Lit;
    out.clip = view.proj * vec4<f32>(s.place, 1.0);
    out.place = s.place;
    out.normal = s.normal;
    out.color = vec4<f32>(to_linear(v.color.rgb), v.color.a);
    out.uv = v.uv;
    return out;
}

@fragment
fn fs_mesh(v: Lit, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let texel = textureSample(paint, paint_sampler, v.uv);
    if (texel.a < 0.5) {
        discard;
    }
    let base = v.color.rgb * to_linear(texel.rgb);
    if (v.color.a > 0.998) {
        return to_screen(base);
    }
    let normal = normalize(select(-v.normal, v.normal, front));
    let level = dot(normal, view.sun.xyz) * 0.5 + 0.5;
    let ramp = select(select(select(0.275, 0.588, level > 0.25), 0.882, level > 0.5), 1.0, level > 0.75);
    let light = SUN_LIGHT * ramp * sunlit(v.place, normal) + ambient(normal);
    let edge = 1.0 - clamp(dot(normalize(view.eye.xyz - v.place), normal), 0.0, 1.0);
    let color = base * light + body.rim.rgb * smoothstep(0.55, 0.95, edge) * body.rim.a;
    return to_screen(mix(color, vec3<f32>(1.0), body.outline.a));
}

struct Line {
    @builtin(position) clip: vec4<f32>,
};

@vertex
fn vs_outline(v: Input) -> Line {
    var out: Line;
    if (v.color.a > 0.998 || v.color.a < 0.002) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let s = skin(v);
    out.clip = view.proj * vec4<f32>(s.place + s.normal * v.color.a * 0.0602, 1.0);
    return out;
}

@fragment
fn fs_outline() -> @location(0) vec4<f32> {
    return vec4<f32>(body.outline.rgb, 1.0);
}
