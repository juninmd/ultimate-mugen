use super::super::pen::{hash, mix, polar, shade, Pen, WHITE};
use super::super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

const NIGHT: [f32; 3] = [0.03, 0.01, 0.05];

pub(super) fn star(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, r) = (sc.halo(), sc.radius());
    for i in 0..10 {
        let angle = -sc.t * 0.35 + i as f32 * TAU / 10.0;
        let long = r * (1.35 + 0.18 * (sc.t * 3.0 + i as f32 * 1.3).sin());
        pen.tri(
            [
                c + polar(angle - 0.1, r * 0.5),
                c + polar(angle + 0.1, r * 0.5),
                c + polar(angle, long),
            ],
            [sc.main; 3],
            [0.55, 0.55, 0.0],
        );
    }
    let points: [Vec2; 10] = std::array::from_fn(|i| {
        let reach = if i % 2 == 0 { r } else { r * 0.42 };
        c + polar(sc.t * 0.35 - PI / 2.0 + i as f32 * TAU / 10.0, reach)
    });
    for i in 0..10 {
        let bright = if i % 2 == 0 { sc.accent } else { sc.main };
        pen.tri(
            [c, points[i], points[(i + 1) % 10]],
            [mix(bright, WHITE, 0.3), bright, bright],
            [0.75, 0.6, 0.6],
        );
    }
    pen.outline(&points, 1.8, WHITE, 0.9);
}

fn corona(pen: &mut Pen, sc: &Scene, c: Vec2, r: f32, rays: usize) {
    for i in 0..rays {
        let angle = i as f32 * TAU / rays as f32 + sc.t * 0.12;
        let wave = 0.5 + 0.5 * (sc.t * 2.4 + i as f32 * 2.7).sin();
        let long = r * (1.18 + 0.5 * wave * hash(i as u32 ^ 13));
        let half = PI / rays as f32;
        pen.tri(
            [
                c + polar(angle - half, r * 0.96),
                c + polar(angle + half, r * 0.96),
                c + polar(angle, long),
            ],
            [sc.accent, sc.accent, sc.main],
            [0.85, 0.85, 0.0],
        );
    }
}

pub(super) fn eclipse(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, r) = (sc.halo(), sc.radius() * (0.9 + 0.1 * f32::from(sc.form)));
    pen.disc(c, vec2(r * 1.7, r * 1.7), [sc.main, sc.main], [0.7, 0.0]);
    corona(pen, sc, c, r, 14 + 6 * sc.form as usize);
    pen.disc(c, vec2(r, r), [NIGHT, NIGHT], [1.0, 1.0]);
    pen.ring(c, r, 2.6, sc.accent, 1.0);
    if sc.form >= 2 {
        pen.disc(
            c + polar(-0.7, r),
            vec2(r * 0.34, r * 0.34),
            [WHITE, sc.accent],
            [1.0, 0.0],
        );
    }
    if sc.form >= 3 {
        pen.ring(c, r * 1.42, 1.4, WHITE, 0.8);
        for i in 0..8 {
            let angle = -sc.t * 0.8 + i as f32 * TAU / 8.0;
            pen.blade(
                c + polar(angle, r * 1.32),
                c + polar(angle, r * 1.62),
                6.0,
                [WHITE, sc.accent],
                0.9,
            );
        }
    }
}

pub(super) fn moon(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (r, dark) = (sc.radius() * 0.98, sc.form >= 2);
    let c = sc.halo() - vec2(sc.facing * r * 0.35, r * 0.16);
    let (body, rim) = if dark {
        (NIGHT, sc.main)
    } else {
        (mix(sc.accent, WHITE, 0.35), sc.accent)
    };
    pen.disc(c, vec2(r * 1.55, r * 1.55), [sc.main, sc.main], [0.8, 0.0]);
    pen.disc(c, vec2(r, r), [body, body], [0.96; 2]);
    let spot = if dark {
        shade(sc.main, 0.3)
    } else {
        mix(sc.accent, sc.main, 0.28)
    };
    for (x, y, size) in [
        (-0.38, -0.28, 0.24),
        (0.3, -0.45, 0.15),
        (0.1, 0.22, 0.3),
        (-0.42, 0.42, 0.13),
        (0.55, 0.12, 0.12),
    ] {
        pen.disc(
            c + vec2(x, y) * r,
            vec2(size, size) * r,
            [spot, spot],
            [0.7, 0.55],
        );
    }
    pen.ring(c, r, 2.0, rim, 1.0);
    for i in 0..3 {
        let drift = (sc.t * 0.5 + i as f32 * 1.9).sin() * 14.0;
        let y = c.y + r * (0.35 + 0.28 * i as f32);
        pen.quad(
            [
                vec2(c.x + drift - r * 1.5, y),
                vec2(c.x + drift, y - 4.0),
                vec2(c.x + drift + r * 1.5, y),
                vec2(c.x + drift, y + 4.0),
            ],
            [shade(sc.main, 0.35); 4],
            [0.0, 0.85, 0.0, 0.85],
        );
    }
}

pub(super) fn snowflake(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, r) = (sc.halo(), sc.radius() * 1.15);
    pen.disc(c, vec2(r, r), [sc.main, sc.main], [0.45, 0.0]);
    for arm in 0..6 {
        let angle = sc.t * 0.3 + arm as f32 * PI / 3.0;
        pen.stroke(c, c + polar(angle, r), [3.4, 1.4], sc.accent, [0.95; 2]);
        for (at, size) in [(0.42, 0.3), (0.68, 0.22), (0.88, 0.12)] {
            let joint = c + polar(angle, r * at);
            for lean in [-PI / 3.2, PI / 3.2] {
                pen.stroke(
                    joint,
                    joint + polar(angle + lean, r * size),
                    [2.2, 0.9],
                    sc.accent,
                    [0.95; 2],
                );
            }
        }
        pen.stroke(
            c + polar(angle, r * 0.25),
            c + polar(angle + PI / 3.0, r * 0.25),
            [1.6; 2],
            WHITE,
            [0.95; 2],
        );
    }
    let brow = vec2(0.0, -sc.h * 0.98);
    for i in 0..5 {
        let u = i as f32 - 2.0;
        let tall = (15.0 - u.abs() * 3.4) * sc.grow;
        let base = brow + vec2(u * 5.2, u.abs() * 1.4);
        pen.blade(
            base,
            base + vec2(u * 2.2, -tall),
            5.0,
            [WHITE, sc.main],
            0.95,
        );
    }
}

pub(super) fn cyclone(pen: &mut Pen, sc: &Scene) {
    let floors = 11;
    for i in 0..floors {
        let u = i as f32 / (floors - 1) as f32;
        let wide = (13.0 + 46.0 * u.powf(1.3)) * sc.k * sc.grow;
        let spin = sc.t * (9.0 - 4.0 * u) + i as f32 * 0.9;
        let c = vec2((sc.t * 2.2 + u * 5.0).sin() * 5.0 * u, -sc.h * 1.75 * u);
        for half in 0..2 {
            let start = spin + half as f32 * PI;
            let span = if sc.front {
                [0.15, PI * 0.42]
            } else {
                [PI, TAU]
            };
            let shift = if sc.front { start.rem_euclid(PI) } else { 0.0 };
            if (sc.front && shift + span[1] > PI) || (!sc.front && half == 1) {
                continue;
            }
            let tone = if (i + half) % 2 == 0 {
                sc.main
            } else {
                sc.accent
            };
            pen.arc(
                c,
                vec2(wide, wide * 0.26),
                [span[0] + shift, span[1] + shift],
                3.0,
                tone,
                if sc.front { [0.0, 0.8] } else { [0.7; 2] },
            );
        }
    }
    if sc.front {
        return;
    }
    let (eye, r) = (vec2(0.0, -sc.h * 1.62), sc.radius() * 0.62);
    let lid = |sign: f32| -> [Vec2; 9] {
        std::array::from_fn(|i| {
            let u = i as f32 / 4.0 - 1.0;
            eye + vec2(u * r * 1.5, sign * r * 0.62 * (1.0 - u * u))
        })
    };
    pen.disc(eye, vec2(r * 1.7, r), [sc.main, sc.main], [0.75, 0.0]);
    pen.path(&lid(-1.0), 2.4, WHITE, 0.95);
    pen.path(&lid(1.0), 2.4, WHITE, 0.95);
    for i in 0..5 {
        let start = sc.t * 5.0 + i as f32 * TAU / 5.0;
        pen.arc(
            eye,
            vec2(r * 0.52, r * 0.52),
            [start, start + 0.8],
            2.2,
            sc.accent,
            [0.2, 1.0],
        );
    }
    pen.disc(
        eye,
        vec2(r * 0.24, r * 0.24),
        [WHITE, sc.accent],
        [1.0, 0.8],
    );
}
