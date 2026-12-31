use super::super::pen::{hash, mix, polar, shade, Pen, WHITE};
use super::super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

fn sword(pen: &mut Pen, base: Vec2, tip: Vec2, sc: &Scene, colors: [[f32; 3]; 2], alpha: f32) {
    let along = tip - base;
    let unit = along.normalize_or_zero();
    let side = vec2(-unit.y, unit.x);
    let guard = base + along * 0.2;
    pen.stroke(base, guard, [2.6; 2], shade(sc.main, 0.35), [alpha; 2]);
    pen.stroke(
        guard - side * 5.0,
        guard + side * 5.0,
        [2.4; 2],
        sc.accent,
        [alpha; 2],
    );
    pen.blade(guard, tip, 5.4, colors, alpha);
}

fn petals(pen: &mut Pen, sc: &Scene) {
    for i in 0..sc.count(22) as u32 {
        let angle = sc.t * (1.5 + hash(i) * 1.2) + hash(i ^ 9) * TAU;
        if (angle.sin() > 0.0) != sc.front {
            continue;
        }
        let r = (34.0 + 34.0 * hash(i ^ 4)) * sc.k;
        let rise = (sc.t * (0.12 + 0.12 * hash(i ^ 2)) + hash(i ^ 7)).fract();
        let at = vec2(angle.cos() * r, -sc.h * 1.5 * rise + angle.sin() * 9.0);
        let (long, wide) = (
            polar(angle * 2.3 + i as f32, 4.0),
            polar(angle * 2.3 + i as f32 + PI / 2.0, 1.9),
        );
        let fade = (rise * PI).sin().sqrt();
        pen.fan(
            &[at - long, at + wide, at + long, at - wide],
            if i % 3 == 0 { sc.accent } else { sc.main },
            fade,
        );
    }
}

pub(super) fn thousand_blades(pen: &mut Pen, sc: &Scene) {
    if !sc.front {
        let count = 7 + 2 * sc.form as usize;
        let hub = vec2(0.0, -sc.h * 0.3);
        for i in 0..count {
            let u = i as f32 / (count - 1) as f32;
            let angle = PI + PI * u;
            let bob = (sc.t * 2.0 + i as f32 * 0.8).sin() * 2.5;
            let near = hub + polar(angle, 34.0 * sc.k + bob);
            let far = hub + polar(angle, (34.0 + 66.0 * sc.grow) * sc.k + bob);
            sword(
                pen,
                near,
                far,
                sc,
                [mix(sc.accent, WHITE, 0.6), sc.main],
                0.95,
            );
        }
    }
    petals(pen, sc);
}

pub(super) fn ice_blades(pen: &mut Pen, sc: &Scene) {
    if !sc.front {
        let c = sc.halo();
        let r = sc.radius();
        pen.disc(
            c,
            vec2(r * 1.05, r * 1.05),
            [mix(sc.accent, WHITE, 0.4), sc.main],
            [0.5, 0.12],
        );
        pen.crescent(
            c,
            r * 1.22,
            vec2(-sc.facing * r * 0.42, r * 0.1),
            sc.accent,
            0.95,
        );
    }
    let count = 6 + 2 * sc.form as usize;
    for i in 0..count {
        let angle = sc.t * 1.1 + i as f32 * TAU / count as f32;
        if (angle.sin() > 0.0) != sc.front {
            continue;
        }
        let at = vec2(angle.cos() * 54.0 * sc.k, -sc.h * 0.62 + angle.sin() * 13.0);
        let tall = (if sc.front { 17.0 } else { 26.0 }) * sc.grow;
        pen.blade(
            at - vec2(0.0, tall),
            at + vec2(0.0, tall),
            7.5,
            [WHITE, sc.main],
            0.95,
        );
    }
}

pub(super) fn crescents(pen: &mut Pen, sc: &Scene) {
    let (c, r) = (sc.halo(), sc.radius() * 1.3);
    if sc.front {
        return;
    }
    pen.disc(c, vec2(r * 1.2, r * 1.2), [sc.main, sc.main], [0.5, 0.0]);
    for (i, turn) in [0.0, PI].iter().enumerate() {
        let lean = -0.7 + turn + (sc.t * 1.4 + i as f32).sin() * 0.12;
        let bite = polar(lean, r * 0.5);
        pen.crescent(c - bite * 0.16, r * 1.08, bite, sc.main, 1.0);
        pen.crescent(c, r, bite * 0.86, [0.03, 0.0, 0.02], 1.0);
        pen.crescent(c + bite * 0.12, r * 0.92, bite * 0.3, sc.accent, 0.9);
    }
    for side in [-1.0f32, 1.0] {
        let base = vec2(side * 8.0, -sc.h * 0.98);
        let bend = base + vec2(side * 15.0, -5.0) * sc.grow;
        let tip = bend + vec2(side * 3.0, -24.0) * sc.grow;
        pen.stroke(base, bend, [6.0, 5.0], WHITE, [0.95; 2]);
        pen.stroke(bend, tip, [5.0, 0.6], WHITE, [0.95; 2]);
        pen.stroke(
            base + (bend - base) * 0.4,
            base + (bend - base) * 0.62,
            [5.8; 2],
            sc.main,
            [1.0; 2],
        );
    }
}

fn whirl(
    pen: &mut Pen,
    c: Vec2,
    r: f32,
    turn: f32,
    blades: usize,
    colors: [[f32; 3]; 2],
    alpha: f32,
) {
    for i in 0..blades {
        let angle = turn + i as f32 * TAU / blades as f32;
        let step = TAU / blades as f32;
        pen.fan(
            &[
                c,
                c + polar(angle, r),
                c + polar(angle + step * 0.35, r * 0.86),
                c + polar(angle + step * 0.55, r * 0.5),
            ],
            colors[i % 2],
            alpha,
        );
        pen.stroke(
            c,
            c + polar(angle, r),
            [1.0, 1.8],
            WHITE,
            [alpha * 0.4, alpha],
        );
    }
    pen.disc(c, vec2(r, r) * 0.16, [WHITE, colors[1]], [1.0, 1.0]);
}

pub(super) fn pinwheel(pen: &mut Pen, sc: &Scene) {
    if !sc.front {
        whirl(
            pen,
            sc.halo(),
            sc.radius() * 1.3 * sc.grow,
            sc.t * 4.2 * sc.facing,
            8,
            [sc.main, sc.accent],
            0.72,
        );
        pen.ring(sc.halo(), sc.radius() * 1.36, 1.6, WHITE, 0.6);
    }
    for i in 0..2 + sc.form as usize {
        let angle = sc.t * 3.4 + i as f32 * TAU / (2 + sc.form as usize) as f32;
        if (angle.sin() > 0.0) == sc.front {
            let at = vec2(angle.cos() * 60.0 * sc.k, -sc.h * 0.55 + angle.sin() * 16.0);
            whirl(pen, at, 9.0, sc.t * 15.0, 4, [sc.accent, sc.main], 1.0);
        }
    }
}

pub(super) fn crown(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let (c, r) = (sc.halo(), sc.radius());
    for i in 0..12 {
        let angle = i as f32 * TAU / 12.0 + PI / 12.0;
        let long =
            r * if i % 2 == 0 { 1.5 } else { 1.15 } * (0.95 + 0.05 * (sc.t * 3.0 + i as f32).sin());
        pen.blade(
            c + polar(angle, r * 0.72),
            c + polar(angle, long * sc.grow.max(0.8)),
            8.0,
            [sc.accent, sc.main],
            0.85,
        );
    }
    pen.ring(c, r * 0.78, 3.0, sc.main, 0.9);
    pen.ring(c, r * 0.7, 1.2, sc.accent, 0.95);
    let brow = vec2(0.0, -sc.h * 1.24 + (sc.t * 2.0).sin() * 2.0);
    let wide = 17.0 * sc.k;
    let gold = sc.accent;
    let rim: [Vec2; 7] = [
        (-1.0, 0.5),
        (-1.12, -0.62),
        (-0.52, -0.05),
        (0.0, -1.0),
        (0.52, -0.05),
        (1.12, -0.62),
        (1.0, 0.5),
    ]
    .map(|(x, y)| brow + vec2(x * wide, y * wide * 0.8));
    let center = brow + vec2(0.0, wide * 0.4);
    for pair in rim.windows(2) {
        pen.tri(
            [center, pair[0], pair[1]],
            [shade(gold, 0.8), gold, gold],
            [1.0; 3],
        );
    }
    pen.outline(&rim, 1.3, WHITE, 0.95);
    for x in [-0.55, 0.0, 0.55] {
        pen.disc(
            brow + vec2(x * wide, wide * 0.18),
            vec2(2.2, 2.6),
            [WHITE, sc.main],
            [1.0, 1.0],
        );
    }
}
