use super::pen::{hash, mix, polar, shade, Pen, Rgb};
use super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

pub(super) fn tongues(
    pen: &mut Pen,
    sc: &Scene,
    width: f32,
    height: f32,
    speed: f32,
    colors: [Rgb; 2],
    alpha: f32,
) {
    const COUNT: usize = 11;
    for i in 0..COUNT {
        let u = i as f32 / (COUNT - 1) as f32 - 0.5;
        let phase = sc.t * (speed + i as f32 * 0.6) + i as f32 * 1.9;
        let rise = height * (1.0 - u.abs() * 1.3) * (0.62 + 0.38 * phase.sin().abs());
        let x = u * width;
        let sway = (phase * 0.7).sin() * 7.0;
        let half = width * 0.085;
        let belly = vec2(x + sway * 0.3, -rise * 0.4);
        pen.quad(
            [
                vec2(x - half, 0.0),
                vec2(x + half, 0.0),
                belly + vec2(half * 1.1, 0.0),
                belly - vec2(half * 1.1, 0.0),
            ],
            [colors[0], colors[0], colors[1], colors[1]],
            [alpha; 4],
        );
        pen.tri(
            [
                belly - vec2(half * 1.1, 0.0),
                belly + vec2(half * 1.1, 0.0),
                vec2(x + sway, -rise),
            ],
            [colors[1]; 3],
            [alpha, alpha, 0.0],
        );
    }
}

pub(super) fn flake(pen: &mut Pen, at: Vec2, radius: f32, turn: f32, color: Rgb, alpha: f32) {
    for arm in 0..3 {
        let d = polar(turn + arm as f32 * PI / 3.0, radius);
        pen.stroke(at - d, at + d, [0.8; 2], color, [alpha; 2]);
    }
}

pub(super) fn bolt(
    pen: &mut Pen,
    from: Vec2,
    to: Vec2,
    seed: u32,
    width: f32,
    colors: [Rgb; 2],
    alpha: f32,
) {
    const STEPS: usize = 6;
    let along = to - from;
    let side = vec2(-along.y, along.x).normalize_or_zero();
    let mut points = [from; STEPS + 1];
    for (i, point) in points.iter_mut().enumerate().skip(1) {
        let t = i as f32 / STEPS as f32;
        let jitter = if i == STEPS {
            0.0
        } else {
            (hash(seed ^ (i as u32 * 53)) - 0.5) * along.length() * 0.28
        };
        *point = from + along * t + side * jitter;
    }
    pen.path(&points, width * 3.0, colors[0], alpha * 0.35);
    pen.path(&points, width, colors[1], alpha);
}

pub(super) fn ribbon(
    pen: &mut Pen,
    sc: &Scene,
    phase: f32,
    turns: f32,
    radius: [f32; 2],
    span: [f32; 2],
    width: f32,
    colors: [Rgb; 2],
    alpha: f32,
) {
    const STEPS: usize = 34;
    let point = |t: f32| {
        let angle = phase + t * turns * TAU;
        let r = radius[0] + (radius[1] - radius[0]) * t;
        (
            vec2(
                angle.cos() * r,
                span[0] + (span[1] - span[0]) * t + angle.sin() * r * 0.24,
            ),
            angle.sin() > 0.0,
        )
    };
    for i in 0..STEPS {
        let t = i as f32 / STEPS as f32;
        let ((a, front), (b, _)) = (point(t), point(t + 1.0 / STEPS as f32));
        if front != sc.front {
            continue;
        }
        let body = (t * PI).sin();
        let fade = alpha * body.sqrt() * if front { 1.0 } else { 0.7 };
        pen.stroke(a, b, [width * (0.4 + body); 2], colors[0], [fade * 0.75; 2]);
        pen.stroke(
            a - vec2(0.0, width * 0.3),
            b - vec2(0.0, width * 0.3),
            [width * 0.28 * (0.4 + body); 2],
            colors[1],
            [fade; 2],
        );
    }
}

pub(super) fn rock(
    pen: &mut Pen,
    at: Vec2,
    size: f32,
    turn: f32,
    seed: u32,
    sc: &Scene,
    alpha: f32,
) {
    let corner = |i: usize| {
        at + polar(
            turn + i as f32 * TAU / 6.0,
            size * (0.7 + 0.5 * hash(seed ^ (i as u32 * 19))),
        )
    };
    let corners: [Vec2; 6] = std::array::from_fn(corner);
    let stone = mix(sc.main, [0.42, 0.33, 0.26], 0.62);
    for i in 0..6 {
        let next = corners[(i + 1) % 6];
        let lit = ((corners[i] + next) * 0.5 - at).normalize_or_zero().y;
        pen.tri(
            [at, corners[i], next],
            [shade(stone, 1.0 - lit * 0.45); 3],
            [alpha; 3],
        );
    }
    pen.path(&[corners[1], at, corners[4]], 0.9, sc.accent, alpha * 0.8);
}
