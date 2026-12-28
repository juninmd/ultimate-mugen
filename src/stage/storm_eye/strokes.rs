use crate::boss_arena::glow::faded;
use crate::gfx::*;

const JOINTS: u32 = 9;

fn noise(seed: u32) -> f32 {
    crate::boss_arena::glow::scatter(seed, 77) - 0.5
}

pub(crate) fn arc(from: Vec2, to: Vec2, seed: u32, wild: f32, width: f32, tone: Color) {
    let along = to - from;
    let side = vec2(-along.y, along.x);
    let mut last = from;
    for joint in 1..=JOINTS {
        let t = joint as f32 / JOINTS as f32;
        let sway = if joint == JOINTS {
            0.0
        } else {
            noise(seed.wrapping_mul(31).wrapping_add(joint)) * wild
        };
        let next = from + along * t + side * sway;
        draw_line(
            last.x,
            last.y,
            next.x,
            next.y,
            width * 3.2,
            faded(tone, tone.a * 0.28),
        );
        draw_line(
            last.x,
            last.y,
            next.x,
            next.y,
            width,
            Color::new(1.0, 1.0, 1.0, tone.a),
        );
        last = next;
    }
}

pub(crate) fn band(left: f32, top: f32, right: f32, bottom: f32, start: Color, end: Color) {
    let (near, far) = (left.min(right), left.max(right));
    let (a, b) = if left <= right {
        (start, end)
    } else {
        (end, start)
    };
    crate::poly::grad_h(
        &[
            vec2(near, top),
            vec2(far, top),
            vec2(far, bottom),
            vec2(near, bottom),
        ],
        a,
        b,
    );
}

pub(crate) fn crescent(center: Vec2, half_tall: f32, deep: f32, dir: f32, tone: Color) {
    const SLICES: usize = 12;
    let rim = |k: usize, bulge: f32| {
        let t = k as f32 / SLICES as f32 * 2.0 - 1.0;
        center + vec2(dir * bulge * (1.0 - t * t), t * half_tall)
    };
    for k in 0..SLICES {
        let (outer, inner) = (
            [rim(k, deep), rim(k + 1, deep)],
            [rim(k, deep * 0.35), rim(k + 1, deep * 0.35)],
        );
        draw_triangle(outer[0], outer[1], inner[0], tone);
        draw_triangle(outer[1], inner[1], inner[0], tone);
        draw_line(
            outer[0].x,
            outer[0].y,
            outer[1].x,
            outer[1].y,
            deep * 0.10,
            Color::new(1.0, 1.0, 1.0, tone.a),
        );
    }
}
