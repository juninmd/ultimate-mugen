use crate::fight::vfx::awakening::pen::{hash, mix, polar, shade, Pen, Rgb, WHITE};
use crate::fight::vfx::quality;
use crate::gfx::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

fn seeded(i: usize, salt: u32) -> f32 {
    hash(
        (i as u32)
            .wrapping_mul(97)
            .wrapping_add(salt.wrapping_mul(7919)),
    )
}

pub(super) fn rays(
    pen: &mut Pen,
    center: Vec2,
    n: usize,
    reach: f32,
    turn: f32,
    color: Rgb,
    alpha: f32,
) {
    for i in 0..n {
        let angle = (i as f32 + seeded(i, 3)) * TAU / n as f32 + turn;
        let half = TAU / n as f32 * (0.12 + 0.3 * seeded(i, 5));
        let long = reach * (0.7 + 0.3 * seeded(i, 9));
        pen.tri(
            [
                center,
                center + polar(angle - half, long),
                center + polar(angle + half, long),
            ],
            [mix(color, WHITE, 0.5), color, color],
            [alpha, 0.0, 0.0],
        );
    }
}

pub(super) fn gather(
    pen: &mut Pen,
    center: Vec2,
    n: usize,
    radii: [f32; 2],
    t: f32,
    color: Rgb,
    alpha: f32,
) {
    for i in 0..quality::count(n) {
        let phase = (t * (0.9 + 0.9 * seeded(i, 1)) + seeded(i, 2)).fract();
        let angle = seeded(i, 4) * TAU;
        let near = radii[1] + (radii[0] - radii[1]) * phase * phase;
        let long = 26.0 + 90.0 * (1.0 - phase);
        let width = 2.0 + 4.0 * seeded(i, 6);
        pen.stroke(
            center + polar(angle, near),
            center + polar(angle, near + long),
            [width, 0.5],
            color,
            [alpha * phase.sqrt() * (1.0 - phase * 0.4), 0.0],
        );
    }
}

pub(super) fn dashes(
    pen: &mut Pen,
    y: [f32; 2],
    half: f32,
    n: usize,
    t: f32,
    color: Rgb,
    alpha: f32,
) {
    for i in 0..quality::count(n) {
        let long = 120.0 + 360.0 * seeded(i, 1);
        let room = half * 2.0 + long;
        let x = (t * (1500.0 + 1900.0 * seeded(i, 2)) + seeded(i, 3) * room) % room - half - long;
        let at = vec2(x, y[0] + (y[1] - y[0]) * seeded(i, 4));
        pen.stroke(
            at,
            at + vec2(long, 0.0),
            [0.5, 2.0 + 5.0 * seeded(i, 5)],
            color,
            [0.0, alpha],
        );
    }
}

pub(super) fn motes(
    pen: &mut Pen,
    center: Vec2,
    spread: Vec2,
    n: usize,
    t: f32,
    colors: [Rgb; 2],
    alpha: f32,
) {
    for i in 0..quality::count(n) {
        let phase = (t * (0.35 + 0.6 * seeded(i, 1)) + seeded(i, 2)).fract();
        let sway = (t * 3.0 + i as f32).sin() * 14.0;
        let at = center
            + vec2(
                (seeded(i, 3) * 2.0 - 1.0) * spread.x + sway,
                spread.y * (0.5 - phase),
            );
        let size = 2.5 + 6.0 * seeded(i, 4);
        let color = colors[i % 2];
        pen.disc(
            at,
            vec2(size * 2.4, size * 2.4),
            [color; 2],
            [alpha * (PI * phase).sin() * 0.6, 0.0],
        );
        pen.disc(
            at,
            vec2(size * 0.5, size * 0.8),
            [WHITE, color],
            [alpha * (PI * phase).sin(); 2],
        );
    }
}

pub(super) fn rocks(pen: &mut Pen, floor: f32, half: f32, n: usize, t: f32, rim: Rgb, alpha: f32) {
    for i in 0..quality::count(n) {
        let phase = (t * (0.32 + 0.3 * seeded(i, 1)) + seeded(i, 2)).fract();
        let at = vec2(
            (seeded(i, 3) * 2.0 - 1.0) * half,
            floor + 30.0 - phase * 430.0,
        );
        let size = 7.0 + 22.0 * seeded(i, 4) * seeded(i, 7);
        let turn = t * 2.4 * (seeded(i, 5) - 0.5) + i as f32;
        let corner = |k: usize| {
            at + polar(
                turn + k as f32 * TAU / 6.0,
                size * (0.65 + 0.5 * seeded(i * 7 + k, 6)),
            )
        };
        let points: [Vec2; 6] = std::array::from_fn(corner);
        let shown = alpha * (1.0 - phase * phase) * (phase * 9.0).min(1.0);
        pen.fan(&points, mix([0.16, 0.13, 0.16], rim, 0.12), shown);
        pen.path(&points[..4], 2.2, mix(rim, WHITE, 0.3), shown * 0.85);
    }
}

pub(super) fn puff(pen: &mut Pen, at: Vec2, size: f32, age: f32, seed: usize, tone: Rgb) {
    if !(0.0..1.0).contains(&age) {
        return;
    }
    let grown = size * (0.45 + 0.75 * age.sqrt());
    let shown = (1.0 - age).powf(1.4);
    for k in 0..7 {
        let angle = (k as f32 + seeded(seed * 7 + k, 2)) * TAU / 7.0;
        let center = at + polar(angle, grown * 0.55) + vec2(0.0, -age * size * 0.35);
        let r = grown * (0.42 + 0.3 * seeded(seed * 7 + k, 3));
        pen.disc(
            center + vec2(0.0, r * 0.12),
            vec2(r, r) * 1.12,
            [shade(tone, 0.55); 2],
            [shown * 0.55, 0.0],
        );
        pen.disc(
            center,
            vec2(r, r),
            [tone, shade(tone, 0.86)],
            [shown * 0.95, shown * 0.12],
        );
    }
}

pub(super) fn bolt(
    pen: &mut Pen,
    from: Vec2,
    to: Vec2,
    seed: u32,
    width: f32,
    color: Rgb,
    alpha: f32,
) {
    const JOINTS: usize = 9;
    let along = to - from;
    let side = vec2(-along.y, along.x) * 0.13;
    let mut points = [from; JOINTS + 1];
    for (i, point) in points.iter_mut().enumerate().skip(1) {
        let k = i as f32 / JOINTS as f32;
        let off = if i == JOINTS {
            0.0
        } else {
            hash(seed.wrapping_mul(31).wrapping_add(i as u32 * 131)) * 2.0 - 1.0
        };
        *point = from + along * k + side * off;
    }
    pen.path(&points, width * 3.4, color, alpha * 0.28);
    pen.path(&points, width * 1.5, color, alpha * 0.7);
    pen.path(&points, width * 0.6, WHITE, alpha);
    let fork = points[JOINTS / 2];
    let tip = fork + (along * 0.24 + side * if seed % 2 == 0 { 2.2 } else { -2.2 });
    pen.stroke(
        fork,
        tip,
        [width, 0.4],
        mix(color, WHITE, 0.5),
        [alpha * 0.8, 0.0],
    );
}

pub(super) fn flame(
    pen: &mut Pen,
    feet: Vec2,
    wide: f32,
    tall: f32,
    t: f32,
    colors: [Rgb; 2],
    alpha: f32,
) {
    const STEPS: usize = 56;
    for (layer, (grow, color, shown)) in [
        (1.2, colors[0], 0.42),
        (0.92, colors[0], 0.5),
        (0.66, colors[1], 0.42),
    ]
    .into_iter()
    .enumerate()
    {
        for side in [-1.0f32, 1.0] {
            let phase = side * 1.3 + layer as f32 * 2.1;
            let edge = |i: usize, spread: f32| {
                let v = i as f32 / STEPS as f32;
                let body = (v * 6.0).min(1.0).sqrt() * (1.0 - v * v).max(0.0).powf(0.8);
                let tongues = 0.13 * (v * 21.0 - t * 15.0 + phase).sin()
                    + 0.07 * (v * 47.0 - t * 27.0 + phase).sin();
                let reach = wide * grow * body * (0.86 + tongues * (0.4 + v)) * spread;
                feet + vec2(side * reach, 14.0 - v * tall * (0.8 + 0.22 * grow))
            };
            for i in 0..STEPS {
                let fade = |i: usize| alpha * shown * (1.0 - (i as f32 / STEPS as f32).powi(2));
                let (low, high) = (fade(i), fade(i + 1));
                pen.quad(
                    [
                        edge(i, 0.0),
                        edge(i, 0.74),
                        edge(i + 1, 0.74),
                        edge(i + 1, 0.0),
                    ],
                    [color; 4],
                    [low * 0.3, low, high, high * 0.3],
                );
                pen.quad(
                    [
                        edge(i, 0.74),
                        edge(i, 1.1),
                        edge(i + 1, 1.1),
                        edge(i + 1, 0.74),
                    ],
                    [color; 4],
                    [low, 0.0, 0.0, high],
                );
            }
        }
    }
}

pub(super) fn orb(pen: &mut Pen, center: Vec2, r: f32, t: f32, color: Rgb, alpha: f32) {
    if r <= 0.5 {
        return;
    }
    let pulse = 1.0 + 0.05 * (t * 31.0).sin();
    pen.disc(
        center,
        vec2(r, r) * 2.3 * pulse,
        [color; 2],
        [alpha * 0.55, 0.0],
    );
    pen.disc(
        center,
        vec2(r, r) * pulse,
        [WHITE, color],
        [alpha, alpha * 0.55],
    );
    pen.disc(center, vec2(r, r) * 0.66, [WHITE; 2], [alpha, alpha * 0.1]);
    for k in 0..3 {
        let turn = t * (5.0 + k as f32) + k as f32 * 2.1;
        pen.arc(
            center,
            vec2(r * 1.12, r * (0.3 + 0.3 * k as f32)),
            [turn, turn + 2.2],
            (r * 0.05).clamp(1.5, 6.0),
            mix(color, WHITE, 0.6),
            [0.0, alpha * 0.8],
        );
    }
}

pub(super) struct Beam {
    pub from: Vec2,
    pub to: f32,
    pub half: f32,
    pub wobble: f32,
}

pub(super) fn beam(pen: &mut Pen, beam: &Beam, t: f32, color: Rgb, alpha: f32) {
    const STEPS: usize = 40;
    if beam.to <= beam.from.x + 1.0 {
        return;
    }
    let x = |i: usize| beam.from.x + (beam.to - beam.from.x) * i as f32 / STEPS as f32;
    let half = |i: usize, grow: f32, side: f32| {
        let open = ((x(i) - beam.from.x) / (beam.half * 1.6))
            .clamp(0.0, 1.0)
            .sqrt();
        let wave =
            (x(i) * 0.021 - t * 34.0 + side).sin() * 0.6 + (x(i) * 0.047 - t * 51.0).sin() * 0.4;
        beam.half * grow * (0.35 + 0.65 * open) * (1.0 + beam.wobble * wave)
    };
    for (grow, center, edge, alphas) in [
        (1.9, color, color, [0.5, 0.0]),
        (1.0, mix(color, WHITE, 0.35), color, [0.95, 0.5]),
        (0.62, WHITE, mix(color, WHITE, 0.6), [1.0, 0.55]),
    ] {
        for side in [-1.0f32, 1.0] {
            for i in 0..STEPS {
                let y = |i: usize| beam.from.y + side * half(i, grow, side);
                let points = [
                    vec2(x(i), beam.from.y),
                    vec2(x(i + 1), beam.from.y),
                    vec2(x(i + 1), y(i + 1)),
                    vec2(x(i), y(i)),
                ];
                pen.quad(
                    points,
                    [center, center, edge, edge],
                    [
                        alphas[0] * alpha,
                        alphas[0] * alpha,
                        alphas[1] * alpha,
                        alphas[1] * alpha,
                    ],
                );
            }
        }
    }
}

pub(super) fn waves(
    pen: &mut Pen,
    center: Vec2,
    flat: f32,
    since: f32,
    n: usize,
    reach: f32,
    color: Rgb,
) {
    for i in 0..n {
        let age = (since - i as f32 * 0.09) / 0.62;
        if (0.0..1.0).contains(&age) {
            let r = reach * (1.0 - (1.0 - age).powi(3));
            pen.arc(
                center,
                vec2(r, r * flat),
                [0.0, TAU],
                26.0 * (1.0 - age) + 2.0,
                color,
                [(1.0 - age) * 0.8; 2],
            );
        }
    }
}
