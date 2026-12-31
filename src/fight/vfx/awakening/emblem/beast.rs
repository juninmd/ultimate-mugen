use super::super::pen::{hash, mix, shade, Pen, WHITE};
use super::super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

fn mirrored(pen: &mut Pen, c: Vec2, k: f32, points: &[(f32, f32)], color: [f32; 3], alpha: f32) {
    for side in [-1.0f32, 1.0] {
        let shape: Vec<Vec2> = points
            .iter()
            .map(|(x, y)| c + vec2(x * side, *y) * k)
            .collect();
        pen.fan(&shape, color, alpha);
    }
}

fn eyes(pen: &mut Pen, sc: &Scene, c: Vec2, k: f32, points: &[(f32, f32)], color: [f32; 3]) {
    let blink = 0.85 + 0.15 * (sc.t * 7.0).sin();
    for side in [-1.0f32, 1.0] {
        let middle = points
            .iter()
            .fold(Vec2::ZERO, |sum, (x, y)| sum + vec2(x * side, *y))
            / points.len() as f32;
        pen.disc(
            c + middle * k,
            vec2(0.3, 0.2) * k,
            [color, color],
            [0.9 * blink, 0.0],
        );
    }
    mirrored(pen, c, k, points, mix(color, WHITE, 0.55), blink);
}

pub(super) fn wolf(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, k) = (sc.halo() - vec2(0.0, sc.h * 0.22), sc.radius() * 1.12);
    let (fur, dark) = (mix(sc.main, WHITE, 0.25), shade(sc.main, 0.42));
    pen.disc(c, vec2(k * 1.5, k * 1.4), [sc.main, sc.main], [0.5, 0.0]);
    mirrored(
        pen,
        c,
        k,
        &[(0.22, -0.52), (0.62, -1.16), (0.78, -0.3)],
        fur,
        0.9,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.36, -0.56), (0.6, -0.98), (0.68, -0.42)],
        dark,
        0.9,
    );
    mirrored(
        pen,
        c,
        k,
        &[
            (0.0, -0.1),
            (0.0, -0.62),
            (0.3, -0.6),
            (0.78, -0.3),
            (0.98, 0.12),
            (0.74, 0.14),
            (0.84, 0.44),
            (0.52, 0.4),
            (0.24, 0.62),
            (0.0, 0.5),
        ],
        fur,
        0.88,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.0, -0.5), (0.12, -0.36), (0.2, 0.16), (0.0, 0.2)],
        mix(fur, WHITE, 0.45),
        0.9,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.0, 0.16), (0.26, 0.22), (0.22, 0.58), (0.0, 0.76)],
        dark,
        0.95,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.0, 0.18), (0.13, 0.2), (0.0, 0.34)],
        [0.05, 0.04, 0.06],
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.07, 0.42), (0.17, 0.4), (0.13, 0.62)],
        WHITE,
        1.0,
    );
    eyes(
        pen,
        sc,
        c,
        k,
        &[(0.2, -0.02), (0.5, -0.2), (0.42, 0.02), (0.28, 0.06)],
        sc.accent,
    );
}

pub(super) fn oni(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, k) = (sc.halo() - vec2(0.0, sc.h * 0.24), sc.radius() * 1.1);
    let (skin, dark) = (shade(sc.main, 0.72), shade(sc.main, 0.2));
    pen.disc(c, vec2(k * 1.6, k * 1.5), [sc.main, sc.main], [0.6, 0.0]);
    for i in 0..7 {
        let u = i as f32 / 3.0 - 1.0;
        let sway = (sc.t * 5.0 + i as f32 * 1.7).sin() * 0.1;
        let base = c + vec2(u * 0.6, -0.42) * k;
        pen.tri(
            [
                base - vec2(0.15 * k, 0.0),
                base + vec2(0.15 * k, 0.0),
                c + vec2(u * 0.85 + sway, -1.3 + u.abs() * 0.5) * k,
            ],
            [sc.main; 3],
            [0.9, 0.9, 0.0],
        );
    }
    mirrored(
        pen,
        c,
        k,
        &[
            (0.0, 0.0),
            (0.0, -0.55),
            (0.42, -0.6),
            (0.74, -0.28),
            (0.76, 0.22),
            (0.5, 0.66),
            (0.22, 0.86),
            (0.0, 0.8),
        ],
        skin,
        0.95,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.24, -0.5), (0.52, -0.56), (0.66, -0.98), (0.44, -0.84)],
        sc.accent,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.44, -0.84), (0.66, -0.98), (0.56, -1.42)],
        WHITE,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[
            (0.04, -0.08),
            (0.16, -0.3),
            (0.62, -0.46),
            (0.58, -0.28),
            (0.2, -0.1),
        ],
        dark,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.0, -0.06), (0.12, 0.2), (0.0, 0.26)],
        dark,
        0.8,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.0, 0.4), (0.48, 0.3), (0.42, 0.62), (0.0, 0.66)],
        dark,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.24, 0.6), (0.4, 0.58), (0.36, 0.16)],
        WHITE,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.04, 0.4), (0.18, 0.38), (0.11, 0.54)],
        WHITE,
        1.0,
    );
    eyes(
        pen,
        sc,
        c,
        k,
        &[(0.18, -0.04), (0.52, -0.22), (0.46, 0.0), (0.28, 0.06)],
        sc.accent,
    );
}

fn coil(sc: &Scene, t: f32) -> (Vec2, f32) {
    let angle = sc.t * 1.8 * sc.facing + t * TAU * 1.9;
    let wide = (48.0 - 22.0 * t) * sc.k;
    let y = -sc.h * (0.02 + 1.42 * t * sc.grow);
    (vec2(angle.cos() * wide, y + angle.sin() * 9.0), angle.sin())
}

pub(super) fn dragon(pen: &mut Pen, sc: &Scene) {
    const STEPS: usize = 58;
    let belly = mix(sc.accent, WHITE, 0.3);
    for i in 0..STEPS {
        let t = i as f32 / STEPS as f32;
        let ((a, depth), (b, _)) = (coil(sc, t), coil(sc, t + 1.0 / STEPS as f32));
        if (depth > 0.0) != sc.front {
            continue;
        }
        let girth = 11.0 * (t * 3.2).min(1.0) * (1.0 - t * 0.25);
        let tone = if depth > 0.0 {
            sc.main
        } else {
            shade(sc.main, 0.55)
        };
        pen.stroke(a, b, [girth; 2], tone, [0.95; 2]);
        pen.stroke(
            a + vec2(0.0, girth * 0.26),
            b + vec2(0.0, girth * 0.26),
            [girth * 0.36; 2],
            belly,
            [0.9; 2],
        );
        if i % 3 == 0 {
            let spine = a - vec2(0.0, girth * 0.45);
            pen.tri(
                [
                    spine - vec2(2.6, 0.0),
                    spine + vec2(2.6, 0.0),
                    spine - vec2(0.0, 5.0),
                ],
                [sc.accent; 3],
                [1.0; 3],
            );
        }
    }
    let ((head, depth), (neck, _)) = (coil(sc, 1.0), coil(sc, 0.965));
    if (depth > 0.0) == sc.front {
        dragon_head(pen, sc, head, if head.x >= neck.x { 1.0 } else { -1.0 });
    }
}

fn dragon_head(pen: &mut Pen, sc: &Scene, at: Vec2, dir: f32) {
    let k = 17.0;
    let shape = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points
            .iter()
            .map(|(x, y)| at + vec2(x * dir, *y) * k)
            .collect()
    };
    for (i, (x, y)) in [(-0.9, -0.5), (-1.15, 0.0), (-0.9, 0.5)].iter().enumerate() {
        let wave = (sc.t * 6.0 + i as f32).sin() * 0.15;
        pen.fan(
            &shape(&[
                (-0.2, y * 0.5 - 0.2),
                (*x, y + wave),
                (-0.2, y * 0.5 + 0.25),
            ]),
            sc.accent,
            0.95,
        );
    }
    pen.fan(
        &shape(&[
            (-0.35, -0.5),
            (0.2, -0.55),
            (0.7, -0.24),
            (1.25, -0.24),
            (1.3, 0.04),
            (0.5, 0.14),
            (-0.3, 0.3),
        ]),
        sc.main,
        1.0,
    );
    pen.fan(
        &shape(&[
            (-0.2, 0.2),
            (0.45, 0.24),
            (1.05, 0.42),
            (0.4, 0.55),
            (-0.2, 0.42),
        ]),
        shade(sc.main, 0.7),
        1.0,
    );
    for (x, y) in [(0.6, 0.12), (0.85, 0.1), (1.1, 0.06)] {
        pen.fan(
            &shape(&[(x - 0.07, y), (x + 0.07, y), (x, y + 0.2)]),
            WHITE,
            1.0,
        );
    }
    pen.path(
        &shape(&[(-0.1, -0.5), (-0.55, -0.95), (-1.05, -1.05)]),
        3.0,
        WHITE,
        1.0,
    );
    let whisker = (sc.t * 4.0).sin() * 0.25;
    pen.path(
        &shape(&[(1.2, -0.05), (1.6, -0.3 + whisker), (1.3, -0.8 + whisker)]),
        1.1,
        sc.accent,
        1.0,
    );
    pen.disc(
        shape(&[(0.35, -0.2)])[0],
        vec2(2.4, 1.8),
        [WHITE, sc.accent],
        [1.0; 2],
    );
}

pub(super) fn ape(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, k) = (sc.halo() - vec2(0.0, sc.h * 0.2), sc.radius() * 1.2);
    let (fur, face) = (shade(sc.main, 0.4), shade(sc.main, 0.75));
    pen.disc(
        c - vec2(0.0, k * 0.1),
        vec2(k * 1.35, k * 1.35),
        [mix(sc.accent, WHITE, 0.5), sc.accent],
        [0.95, 0.85],
    );
    pen.disc(
        c - vec2(0.0, k * 0.1),
        vec2(k * 1.9, k * 1.9),
        [sc.accent, sc.accent],
        [0.5, 0.0],
    );
    mirrored(
        pen,
        c,
        k,
        &[
            (0.0, 0.9),
            (0.0, 0.1),
            (0.7, 0.3),
            (1.3, 0.72),
            (1.5, 1.3),
            (0.0, 1.3),
        ],
        fur,
        0.95,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.62, -0.3), (0.92, -0.42), (0.96, -0.08), (0.64, 0.06)],
        fur,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[
            (0.0, 0.0),
            (0.0, -0.88),
            (0.3, -0.8),
            (0.6, -0.5),
            (0.72, 0.0),
            (0.56, 0.42),
            (0.0, 0.5),
        ],
        fur,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[
            (0.0, -0.2),
            (0.12, -0.42),
            (0.46, -0.4),
            (0.54, -0.1),
            (0.36, 0.08),
            (0.0, 0.1),
        ],
        face,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[
            (0.0, 0.0),
            (0.34, 0.02),
            (0.5, 0.36),
            (0.38, 0.64),
            (0.0, 0.7),
        ],
        face,
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.0, 0.3), (0.38, 0.26), (0.32, 0.54), (0.0, 0.56)],
        [0.12, 0.02, 0.03],
        1.0,
    );
    mirrored(
        pen,
        c,
        k,
        &[(0.2, 0.28), (0.32, 0.27), (0.27, 0.48)],
        WHITE,
        1.0,
    );
    eyes(
        pen,
        sc,
        c,
        k,
        &[(0.12, -0.14), (0.4, -0.26), (0.38, -0.12), (0.2, -0.06)],
        [1.0, 0.15, 0.1],
    );
}

fn flame_hull(pen: &mut Pen, sc: &Scene, scale: f32, color: [f32; 3], alpha: f32) {
    const RIBS: usize = 13;
    let wide = |v: f32| 40.0 * scale * sc.k * (v * 5.5).min(1.0).sqrt() * (1.0 - v).powf(0.62);
    let tall = sc.h * 1.45 * scale * sc.k;
    for i in 0..RIBS {
        let (v, next) = (i as f32 / RIBS as f32, (i + 1) as f32 / RIBS as f32);
        let (low, high) = (4.0 - tall * v, 4.0 - tall * next);
        pen.quad(
            [
                vec2(-wide(v), low),
                vec2(wide(v), low),
                vec2(wide(next), high),
                vec2(-wide(next), high),
            ],
            [color; 4],
            [
                alpha * (1.0 - v * 0.7),
                alpha * (1.0 - v * 0.7),
                alpha * (1.0 - next * 0.7),
                alpha * (1.0 - next * 0.7),
            ],
        );
        for side in [-1.0f32, 1.0] {
            let flick = 0.55 + 0.45 * (sc.t * 19.0 + i as f32 * 2.3 + side).sin();
            let reach = (8.0 + 13.0 * v) * scale * flick;
            pen.tri(
                [
                    vec2(side * wide(v) * 0.96, low),
                    vec2(side * wide(next) * 0.96, high),
                    vec2(side * (wide(next) + reach * 0.55), high - reach * 1.7),
                ],
                [color; 3],
                [alpha, alpha, 0.1],
            );
        }
    }
}

pub(super) fn ki_blaze(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    for (scale, color, alpha) in [
        (1.22, sc.main, 0.5),
        (1.0, sc.accent, 0.5),
        (0.74, WHITE, 0.4),
    ] {
        flame_hull(pen, sc, scale, color, alpha);
    }
    let tick = (sc.t * 12.0) as u32;
    for b in 0..3u32 {
        let seed = tick.wrapping_mul(59).wrapping_add(b * 401);
        let angle = hash(seed) * PI * 2.0;
        let from = sc.chest() + vec2(angle.cos() * 24.0, angle.sin() * sc.h * 0.4);
        super::super::pieces::bolt(
            pen,
            from,
            from + vec2((hash(seed ^ 5) - 0.5) * 50.0, (hash(seed ^ 6) - 0.5) * 60.0),
            seed,
            1.4,
            [sc.main, sc.accent],
            0.9,
        );
    }
}
