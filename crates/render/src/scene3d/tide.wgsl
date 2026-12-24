struct Water {
    @builtin(position) clip: vec4<f32>,
    @location(0) place: vec3<f32>,
};

const WALL_TURNS = 72u;
const WALL_ROWS = 16u;

fn corner(index: u32) -> vec2<u32> {
    let k = index % 6u;
    return vec2<u32>(select(0u, 1u, k == 1u || k == 3u || k == 4u), select(0u, 1u, k == 2u || k == 4u || k == 5u));
}

@vertex
fn vs_wall(@builtin(vertex_index) index: u32) -> Water {
    let cell = index / 6u;
    let at = corner(index);
    let turn = f32(cell % WALL_TURNS + at.x) / f32(WALL_TURNS) * 6.2831853;
    let k = f32(cell / WALL_TURNS + at.y) / f32(WALL_ROWS);
    let curl = max(0.0, (k - 0.55) / 0.45);
    let reach = 48.0 + 4.0 * sin(k * 1.9) - 9.0 * curl * curl;
    var out: Water;
    out.place = vec3<f32>(sin(turn) * reach, -2.0 + 13.0 * sin(k * 1.62), cos(turn) * reach);
    out.clip = view.proj * vec4<f32>(out.place, 1.0);
    return out;
}

@vertex
fn vs_sea(@builtin(vertex_index) index: u32) -> Water {
    let at = corner(index);
    let turn = f32(index / 6u + at.x) / 64.0 * 6.2831853;
    let reach = select(12.0, 54.0, at.y == 1u);
    var out: Water;
    out.place = vec3<f32>(sin(turn) * reach, -1.7, cos(turn) * reach);
    out.clip = view.proj * vec4<f32>(out.place, 1.0);
    return out;
}

@vertex
fn vs_sky(@builtin(vertex_index) index: u32) -> Water {
    let uv = vec2<f32>(select(-1.0, 3.0, index == 1u), select(-1.0, 3.0, index == 2u));
    let far = view.unproj * vec4<f32>(uv, 1.0, 1.0);
    var out: Water;
    out.place = far.xyz / far.w - view.eye.xyz;
    out.clip = vec4<f32>(uv, 1.0, 1.0);
    return out;
}

@fragment
fn fs_sky(v: Water) -> @location(0) vec4<f32> {
    let dir = normalize(v.place);
    let h = clamp(dir.y, 0.0, 1.0);
    var c = mix(vec3<f32>(1.0, 0.80, 0.60), vec3<f32>(0.96, 0.50, 0.42), smoothstep(0.08, 0.5, h));
    c = mix(c, vec3<f32>(0.36, 0.20, 0.38), smoothstep(0.4, 1.0, h));
    let disc = dot(dir, normalize(vec3<f32>(9.0, 8.0, -7.0)));
    c += vec3<f32>(1.0, 0.72, 0.42) * pow(max(disc, 0.0), 14.0) * 0.45;
    c = mix(c, vec3<f32>(1.0, 0.95, 0.82), smoothstep(0.9915, 0.9925, disc));
    let sweep = vec2<f32>(atan2(dir.x, dir.z) * 3.0 + view.params.x * 0.01, h * 14.4);
    let cloud = smoothstep(0.52, 0.6, fbm(sweep));
    c = mix(c, vec3<f32>(1.0, 0.90, 0.80), cloud * 0.55 * smoothstep(0.05, 0.25, h) * (1.0 - smoothstep(0.6, 0.95, h)));
    return to_screen(c);
}

@fragment
fn fs_wall(v: Water) -> @location(0) vec4<f32> {
    let time = view.params.x;
    let turn = atan2(v.place.x, v.place.z) * 12.0;
    let h = clamp((v.place.y + 2.0) / 13.0, 0.0, 1.0);
    let flow = fbm(vec2<f32>(turn * 0.8 + time * 0.35, h * 5.0 - time * 0.5));
    let strand = fbm(vec2<f32>(turn * 3.2 + flow * 1.6 + time * 0.35, h * 2.2 - time * 0.8));
    var c = mix(vec3<f32>(0.03, 0.24, 0.32), vec3<f32>(0.08, 0.56, 0.60), smoothstep(0.1, 0.75, h + flow * 0.25));
    c = mix(c, vec3<f32>(0.42, 0.88, 0.82), smoothstep(0.62, 0.68, strand) * 0.75);
    let sun = normalize(vec2<f32>(9.0, -7.0));
    c += vec3<f32>(0.9, 0.42, 0.2) * pow(max(dot(normalize(v.place.xz), sun), 0.0), 5.0) * h * 0.55;
    c = mix(c, vec3<f32>(1.0, 0.95, 0.88), smoothstep(0.88, 0.93, h + (flow - 0.5) * 0.22));
    c = mix(c, vec3<f32>(0.93, 0.98, 0.94), 1.0 - smoothstep(0.12, 0.17, h + (strand - 0.5) * 0.14));
    return to_screen(c);
}

@fragment
fn fs_sea(v: Water) -> @location(0) vec4<f32> {
    let time = view.params.x;
    let r = length(v.place.xz);
    let swirl = atan2(v.place.x, v.place.z) + 1.28 * log(r) - time * 0.10;
    let ring = vec2<f32>(cos(swirl), sin(swirl)) * r * 0.5;
    let n = fbm(ring);
    let foam = smoothstep(0.60, 0.64, fbm(ring * 0.9 + n * 1.5));
    var c = mix(vec3<f32>(0.04, 0.33, 0.40), vec3<f32>(0.10, 0.58, 0.60), n);
    c = mix(c, vec3<f32>(0.98, 0.62, 0.48), smoothstep(0.62, 0.9, noise(ring * 1.1 + time * 0.2)) * 0.4);
    c = mix(c, vec3<f32>(0.88, 0.98, 0.94), foam * 0.7);
    c = mix(c, vec3<f32>(0.95, 0.99, 0.96), 1.0 - smoothstep(16.2, 17.2, r + n * 0.8));
    return to_screen(c);
}
