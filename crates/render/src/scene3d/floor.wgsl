const SEAM = 0.035;
const FLOOR_RADIUS = 14.3;

struct Ground {
    @builtin(position) clip: vec4<f32>,
    @location(0) place: vec3<f32>,
};

@vertex
fn vs_floor(@builtin(vertex_index) index: u32) -> Ground {
    let corner = index % 3u;
    let turn = f32(index / 3u + select(0u, 1u, corner == 1u)) / 96.0 * 6.2831853;
    let reach = select(FLOOR_RADIUS, 0.0, corner == 0u);
    var out: Ground;
    out.place = vec3<f32>(sin(turn) * reach, 0.0, cos(turn) * reach);
    out.clip = view.proj * vec4<f32>(out.place, 1.0);
    return out;
}

fn pick(a: vec3<f32>, b: vec3<f32>, seed: f32) -> vec3<f32> {
    return mix(a, b, floor(seed * 4.0) / 3.0);
}

fn tiles(base: vec3<f32>, r: f32, a: f32, blur: f32, inner: f32, outer: f32, count: f32, skew: f32, one: vec3<f32>, two: vec3<f32>) -> vec3<f32> {
    let slot = a / 6.2831853 * count - skew;
    let id = floor(slot);
    let side = min(fract(slot), 1.0 - fract(slot)) / count * 6.2831853 * r;
    let edge = min(min(r - inner, outer - r), select(side, 9.0, count < 2.0));
    let tone = pick(one, two, hash(vec2<f32>((id + count) % count, count + inner)));
    return mix(base, tone, smoothstep(SEAM - blur, SEAM + blur, edge));
}

fn stroke(color: vec3<f32>, r: f32, blur: f32, at: f32, width: f32) -> vec3<f32> {
    return mix(vec3<f32>(0.902, 0.702, 0.29), color, smoothstep(width * 0.5 - blur, width * 0.5 + blur, abs(r - at)));
}

@fragment
fn fs_floor(v: Ground) -> @location(0) vec4<f32> {
    let p = v.place.xz;
    let blur = clamp(length(fwidth(p)) * 0.6, 0.002, 0.2);
    let r = length(p);
    let a = atan2(p.y, p.x);
    let pale = vec3<f32>(0.886, 0.816, 0.733);
    let worn = vec3<f32>(0.812, 0.714, 0.635);
    let rose = vec3<f32>(0.757, 0.604, 0.561);
    let clay = vec3<f32>(0.698, 0.529, 0.498);
    let teal = vec3<f32>(0.192, 0.545, 0.557);
    let deep = vec3<f32>(0.149, 0.459, 0.482);
    var c = vec3<f32>(0.49, 0.376, 0.408);
    if (r < 2.9) {
        c = pale;
        let arm = a + 6.2831853;
        let id = floor((arm + 0.45 * (1.0 - r / 2.687)) / 1.2566371);
        let turn = arm - id * 1.2566371;
        let low = -0.418 + r * (0.385 + 0.025 * r);
        let high = 0.464 + r * (0.02 + 0.0375 * r);
        let inside = min(turn - low, high - turn) * r;
        let tone = select(clay, deep, u32(id) % 2u == 1u);
        c = mix(c, tone, smoothstep(-blur, blur, inside) * step(r, 2.68));
    } else if (r < 3.4) {
        c = tiles(c, r, a, blur, 2.9, 3.4, 36.0, 0.0, deep, teal);
    } else if (r < 5.2) {
        c = tiles(c, r, a, blur, 3.4, 5.2, 16.0, 0.5, worn, pale);
    } else if (r < 7.0) {
        c = tiles(c, r, a, blur, 5.2, 7.0, 22.0, 0.0, clay, rose);
    } else if (r < 8.7) {
        c = tiles(c, r, a, blur, 7.0, 8.7, 28.0, 0.5, worn, pale);
    } else if (r < 9.7) {
        c = tiles(c, r, a, blur, 8.7, 9.7, 60.0, 0.0, deep, teal);
    } else if (r < 11.2) {
        c = tiles(c, r, a, blur, 9.7, 11.2, 36.0, 0.0, worn, pale);
    } else if (r < 12.9) {
        c = tiles(c, r, a, blur, 11.2, 12.9, 40.0, 0.5, worn, pale);
    } else {
        c = tiles(c, r, a, blur, 12.9, 14.4, 48.0, 0.0, clay, rose);
    }
    if (r > 3.4 && r < 8.7) {
        let petal = (fract(a / 0.5235988) * 0.5235988);
        let along = r * cos(petal);
        let across = r * sin(petal);
        let t = clamp((along - 3.5) / 5.1, 0.0, 1.0);
        let bulge = 2.0 * t * (1.0 - t);
        let inside = min(across - bulge * 0.24, bulge * 0.5 - across);
        c = mix(c, vec3<f32>(0.902, 0.702, 0.29), smoothstep(-blur, blur, inside));
    }
    c = stroke(c, r, blur, 8.7, 0.07);
    c = stroke(c, r, blur, 9.7, 0.07);
    c = stroke(c, r, blur, 3.4, 0.06);
    c = stroke(c, r, blur, 2.9, 0.06);
    c = stroke(c, r, blur, 12.9, 0.1);
    let fine = 1.0 - smoothstep(0.02, 0.07, blur);
    let grain = hash(floor(p * vec2<f32>(9.0, 13.0)));
    c = mix(c, vec3<f32>(1.0, 0.957, 0.886), step(0.93, grain) * 0.12 * fine);
    c = mix(c, vec3<f32>(0.298, 0.2, 0.251), step(grain, 0.07) * 0.1 * fine);
    let vein = abs(noise(p * 0.55 + 4.0) + noise(p * 2.3) * 0.16 - 0.58);
    let broken = smoothstep(0.55, 0.7, noise(p * 0.4 + 19.0));
    c = mix(c, vec3<f32>(0.427, 0.302, 0.337), (1.0 - smoothstep(0.004, 0.008 + blur * 0.4, vein)) * broken * 0.45 * fine);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let light = SUN_LIGHT * view.sun.y * sunlit(v.place, up) + SKY_LIGHT;
    return to_screen(to_linear(c) * light);
}
