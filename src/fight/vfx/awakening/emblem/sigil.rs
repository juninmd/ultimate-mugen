use super::super::pen::{hash, mix, polar, shade, Pen, WHITE};
use super::super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

pub(super) fn ropes(pen: &mut Pen, sc: &Scene) {
    let wide = 64.0 * sc.k;
    let span = if sc.front { [0.0, PI] } else { [PI, TAU] };
    for (i, high) in [0.22, 0.5, 0.78].iter().enumerate() {
        let shake = (sc.t * 9.0 + i as f32 * 2.0).sin() * 1.1;
        let c = vec2(0.0, -sc.h * high * sc.grow + shake);
        let tone = if i == 1 { WHITE } else { sc.main };
        pen.arc(
            c,
            vec2(wide, wide * 0.2),
            span,
            4.0,
            shade(tone, 0.55),
            [0.95; 2],
        );
        pen.arc(
            c - vec2(0.0, 0.9),
            vec2(wide, wide * 0.2),
            span,
            2.0,
            tone,
            [0.95; 2],
        );
    }
    for i in 0..4 {
        let angle = PI / 4.0 + i as f32 * PI / 2.0;
        if (angle.sin() > 0.0) != sc.front {
            continue;
        }
        let base = vec2(angle.cos() * wide, angle.sin() * wide * 0.2);
        let top = base - vec2(0.0, sc.h * 0.95 * sc.grow);
        pen.stroke(base, top, [6.0; 2], shade(sc.main, 0.5), [1.0; 2]);
        pen.stroke(base, top, [2.2; 2], sc.accent, [1.0; 2]);
        pen.disc(top, vec2(4.6, 4.6), [WHITE, sc.accent], [1.0; 2]);
    }
    if sc.front {
        return;
    }
    let (c, k) = (sc.halo() - vec2(0.0, sc.h * 0.42), sc.radius() * 0.5);
    let plate: [Vec2; 8] = std::array::from_fn(|i| {
        c + vec2(
            (i as f32 * TAU / 8.0 + PI / 8.0).cos() * 1.35,
            (i as f32 * TAU / 8.0 + PI / 8.0).sin(),
        ) * k
    });
    pen.quad(
        [
            c + vec2(-2.6, -0.42) * k,
            c + vec2(2.6, -0.42) * k,
            c + vec2(2.6, 0.42) * k,
            c + vec2(-2.6, 0.42) * k,
        ],
        [shade(sc.main, 0.4); 4],
        [0.0, 0.0, 0.95, 0.95],
    );
    pen.fan(&plate, sc.accent, 1.0);
    pen.outline(&plate, 2.0, shade(sc.main, 0.5), 1.0);
    let star: [Vec2; 10] = std::array::from_fn(|i| {
        c + polar(
            -PI / 2.0 + i as f32 * TAU / 10.0,
            k * if i % 2 == 0 { 0.7 } else { 0.3 },
        )
    });
    for i in 0..10 {
        pen.tri([c, star[i], star[(i + 1) % 10]], [sc.main; 3], [1.0; 3]);
    }
}

pub(super) fn seal(pen: &mut Pen, sc: &Scene) {
    let (c, r) = (sc.halo(), sc.radius() * 1.2);
    if !sc.front {
        pen.disc(
            c,
            vec2(r, r),
            [shade(sc.main, 0.14), shade(sc.main, 0.2)],
            [0.75, 0.6],
        );
        pen.ring(c, r, 3.0, sc.accent, 0.95);
        pen.ring(c, r * 0.74, 1.4, sc.main, 1.0);
        for i in 0..16u32 {
            let angle = sc.t * 0.5 + i as f32 * TAU / 16.0;
            let at = c + polar(angle, r * 0.87);
            let (along, side) = (polar(angle, 3.6), polar(angle + PI / 2.0, 3.4));
            for stroke in 0..3u32 {
                let seed = i * 37 + stroke * 11;
                let from =
                    at + along * (hash(seed) * 2.0 - 1.0) + side * (hash(seed ^ 3) * 2.0 - 1.0);
                let to =
                    at + along * (hash(seed ^ 5) * 2.0 - 1.0) + side * (hash(seed ^ 6) * 2.0 - 1.0);
                pen.stroke(from, to, [1.6, 0.9], sc.accent, [0.95; 2]);
            }
        }
        for turn in [0.0, PI / 4.0] {
            let corners: [Vec2; 4] = std::array::from_fn(|i| {
                c + polar(-sc.t * 0.7 + turn + i as f32 * PI / 2.0, r * 0.74)
            });
            pen.outline(&corners, 1.5, sc.main, 0.95);
        }
    }
    for i in 0..5 {
        let angle = sc.t * 1.3 + i as f32 * TAU / 5.0;
        if (angle.sin() > 0.0) != sc.front {
            continue;
        }
        let at = vec2(
            angle.cos() * 58.0 * sc.k,
            -sc.h * 0.6 + angle.sin() * 12.0 + (sc.t * 2.0 + i as f32).sin() * 4.0,
        );
        let half = vec2(4.6 * (0.45 + 0.55 * angle.sin().abs()), 9.5);
        pen.quad(
            [
                at - half,
                at + vec2(half.x, -half.y),
                at + half,
                at + vec2(-half.x, half.y),
            ],
            [[0.98, 0.94, 0.82]; 4],
            [1.0; 4],
        );
        pen.stroke(
            at - vec2(0.0, 6.0),
            at + vec2(0.0, 6.0),
            [2.0, 0.9],
            shade(sc.main, 0.3),
            [1.0; 2],
        );
        pen.stroke(
            at - vec2(half.x * 0.6, 2.0),
            at + vec2(half.x * 0.6, -2.0),
            [1.5; 2],
            shade(sc.main, 0.3),
            [1.0; 2],
        );
    }
}

pub(super) fn helm(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, r) = (sc.halo(), sc.radius() * 1.02);
    let (wood, brass) = (
        mix(sc.main, [0.45, 0.27, 0.12], 0.6),
        mix(sc.accent, [1.0, 0.82, 0.4], 0.45),
    );
    let turn = (sc.t * 0.8).sin() * 1.4;
    for i in 0..8 {
        let angle = turn + i as f32 * TAU / 8.0;
        pen.stroke(c, c + polar(angle, r * 1.36), [4.4, 3.4], wood, [0.95; 2]);
        pen.stroke(
            c + polar(angle, r * 1.12),
            c + polar(angle, r * 1.4),
            [3.0, 6.0],
            brass,
            [0.95; 2],
        );
    }
    pen.ring(c, r, 9.0, wood, 0.95);
    pen.ring(c, r * 1.08, 1.8, brass, 1.0);
    pen.ring(c, r * 0.9, 1.4, brass, 1.0);
    pen.disc(c, vec2(r * 0.24, r * 0.24), [WHITE, brass], [1.0; 2]);
}

pub(super) fn lotus(pen: &mut Pen, sc: &Scene) {
    let rows: &[(usize, f32, f32, f32)] = if sc.front {
        &[(5, 0.34, 1.25, 0.0)]
    } else {
        &[
            (9, 1.42, 1.25, 0.2),
            (7, 1.02, 1.0, 0.12),
            (6, 0.66, 0.8, 0.0),
        ]
    };
    let root = vec2(0.0, 3.0);
    for (row, (count, tall, spread, lift)) in rows.iter().enumerate() {
        let open = sc.grow * (0.94 + 0.06 * (sc.t * 1.6 + row as f32).sin());
        for i in 0..*count {
            let u = i as f32 / (*count - 1) as f32 * 2.0 - 1.0;
            let lean = u * spread * open;
            let long = sc.h * tall * sc.k * (1.0 - u.abs() * 0.28);
            let axis = vec2(lean.sin(), -lean.cos());
            let side = vec2(-axis.y, axis.x) * long * 0.17;
            let base = root - vec2(0.0, sc.h * lift);
            let (belly, tip) = (base + axis * long * 0.55, base + axis * long);
            let deep = shade(sc.main, 0.45 + 0.18 * row as f32);
            pen.quad(
                [base, belly - side, tip, belly],
                [deep, sc.main, sc.accent, sc.main],
                [0.8, 0.85, 0.95, 0.8],
            );
            pen.quad(
                [base, belly, tip, belly + side],
                [deep, shade(sc.main, 0.8), sc.accent, shade(sc.main, 0.7)],
                [0.8, 0.8, 0.95, 0.85],
            );
            pen.path(&[belly - side, tip, belly + side], 0.9, sc.accent, 0.9);
        }
    }
}

pub(super) fn reactor(pen: &mut Pen, sc: &Scene) {
    let (c, r) = (sc.halo(), sc.radius() * 1.1);
    if sc.front {
        return;
    }
    pen.disc(c, vec2(r, r), [sc.main, sc.main], [0.5, 0.08]);
    for (ring, (size, segments, speed, width)) in [
        (1.2f32, 6, 0.9f32, 5.0f32),
        (0.92, 3, -1.8, 3.4),
        (0.66, 9, 2.6, 2.4),
    ]
    .iter()
    .enumerate()
    {
        let step = TAU / *segments as f32;
        for i in 0..*segments {
            let start = sc.t * speed + i as f32 * step;
            pen.arc(
                c,
                vec2(r, r) * *size,
                [start, start + step * 0.72],
                *width,
                if ring == 1 { WHITE } else { sc.accent },
                [0.95; 2],
            );
        }
    }
    let hex: [Vec2; 6] = std::array::from_fn(|i| c + polar(i as f32 * TAU / 6.0, r * 0.45));
    pen.outline(&hex, 2.4, sc.main, 1.0);
    for corner in hex {
        let out = c + (corner - c) * 3.1;
        let knee = corner + (corner - c) * 1.2;
        pen.path(&[corner, knee, vec2(out.x, knee.y)], 1.5, sc.accent, 0.85);
        pen.disc(
            vec2(out.x, knee.y),
            vec2(2.6, 2.6),
            [WHITE, sc.accent],
            [1.0; 2],
        );
    }
}

pub(super) fn hourglass(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, r) = (sc.halo(), sc.radius() * 1.15);
    const SPOKES: usize = 12;
    let knot = |i: usize, k: f32| c + polar(i as f32 * TAU / SPOKES as f32 + 0.13, r * 1.35 * k);
    for i in 0..SPOKES {
        pen.stroke(c, knot(i, 1.0), [1.0; 2], sc.accent, [0.9, 0.25]);
        for ring in [0.4, 0.62, 0.84] {
            let sag = (knot(i, ring) + knot(i + 1, ring)) * 0.5
                + (c - (knot(i, ring) + knot(i + 1, ring)) * 0.5) * 0.16;
            pen.path(
                &[knot(i, ring), sag, knot(i + 1, ring)],
                1.0,
                sc.accent,
                0.7,
            );
        }
    }
    let beat = 1.0 + 0.06 * (sc.t * 6.0).sin();
    let (w, h) = (r * 0.52 * beat, r * 0.86 * beat);
    pen.disc(c, vec2(w * 1.9, h * 1.5), [sc.main, sc.main], [0.7, 0.0]);
    for sign in [-1.0f32, 1.0] {
        let far = c + vec2(0.0, h * sign);
        pen.tri(
            [
                c + vec2(0.0, -h * 0.06 * sign),
                far - vec2(w, 0.0),
                far + vec2(w, 0.0),
            ],
            [mix(sc.main, WHITE, 0.35), sc.main, sc.main],
            [1.0; 3],
        );
        pen.outline(
            &[c, far - vec2(w, 0.0), far + vec2(w, 0.0)],
            1.4,
            WHITE,
            0.8,
        );
    }
    for i in 0..8 {
        let side = if i < 4 { -1.0f32 } else { 1.0 };
        let row = (i % 4) as f32;
        let crawl = (sc.t * 5.0 + i as f32 * 1.4).sin() * 3.0;
        let shoulder = c + vec2(side * w * 0.5, (row - 1.5) * h * 0.24);
        let knee = shoulder + vec2(side * r * 0.62, -r * (0.42 - row * 0.12) + crawl) * sc.grow;
        let foot = knee + vec2(side * r * 0.42, r * (0.3 + row * 0.24)) * sc.grow;
        pen.stroke(shoulder, knee, [4.0, 3.0], [0.06, 0.02, 0.04], [1.0; 2]);
        pen.stroke(knee, foot, [3.0, 0.7], [0.06, 0.02, 0.04], [1.0; 2]);
        pen.path(&[shoulder, knee, foot], 0.9, sc.main, 0.95);
    }
}
