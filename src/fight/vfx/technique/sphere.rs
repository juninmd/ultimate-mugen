use super::set::{ramp, Set, Stand};
use super::strokes::{bolt, rays, rocks};
use crate::fight::vfx::awakening::pen::{hash, mix, polar, Pen, Rgb};
use crate::fight::vfx::quality;
use crate::gfx::*;
use std::f32::consts::TAU;

pub(super) const LENGTH: f32 = 2.7;
const THROW: f32 = 1.95;
pub(super) const SKY: [f32; 3] = [0.36, 0.78, 1.0];
const SHINE: Rgb = [1.0, 1.0, 1.0];

pub(super) fn draw(set: &mut Set) {
    let (t, half, star) = (set.t, set.half_wide(), set.star);
    let k = ramp(t, 0.0, THROW);
    let fall = ramp(t, THROW, LENGTH);
    set.quake = 1.0 + 7.0 * k + 6.0 * fall;
    set.sky([0.01, 0.02, 0.09], [0.04, 0.16, 0.38], [0.1, 0.42, 0.62]);
    let r = 60.0 + 200.0 * k + 620.0 * fall * fall;
    let center = vec2(30.0 + 210.0 * fall, 250.0 - 40.0 * k + 270.0 * fall);
    set.light(1.0, |pen| {
        rays(pen, center, 24, 1500.0, t * 0.25, SKY, 0.2 + 0.25 * k);
        offerings(pen, center, r, half, t, k);
    });
    set.ink(1.0, |pen| {
        let ridge = |i: usize| {
            vec2(
                -half + i as f32 * half / 8.0,
                655.0 - 46.0 * hash(i as u32 * 5 + 2) - if i % 3 == 0 { 24.0 } else { 0.0 },
            )
        };
        for i in 0..16 {
            pen.quad(
                [
                    ridge(i),
                    ridge(i + 1),
                    vec2(ridge(i + 1).x, 760.0),
                    vec2(ridge(i).x, 760.0),
                ],
                [[0.01, 0.05, 0.1]; 4],
                [1.0; 4],
            );
        }
        rocks(pen, 690.0, half, 26, t, SKY, 0.9);
    });
    let hero = Stand {
        phase: if fall > 0.0 { 0.72 } else { 0.15 + 0.3 * k },
        at: vec2(-20.0, 664.0),
        tall: 190.0,
        turned: false,
    };
    if fall <= 0.0 {
        set.shadow(hero.at, 80.0);
        set.show(star, &hero, WHITE, Some((SKY, 0.8)));
    }
    set.ink(1.0, |pen| {
        pen.disc(
            center,
            vec2(r, r),
            [[0.3, 0.72, 1.0], [0.1, 0.4, 0.9]],
            [0.85, 0.75],
        )
    });
    set.light(1.0, |pen| ball(pen, center, r, t));
    if fall > 0.0 {
        set.show(star, &hero, WHITE, Some((SKY, 1.0)));
    }
    set.flash(THROW, 0.25, [0.85, 0.95, 1.0]);
    set.veil(
        [0.93, 0.98, 1.0],
        if set.soft_flash {
            0.0
        } else {
            0.8 * ramp(t, LENGTH - 0.28, LENGTH)
        },
    );
}

fn ball(pen: &mut Pen, center: Vec2, r: f32, t: f32) {
    pen.disc(center, vec2(r, r) * 1.75, [SKY; 2], [0.6, 0.0]);
    pen.disc(
        center + vec2(-0.26, -0.3) * r,
        vec2(r, r) * 0.72,
        [SHINE; 2],
        [0.85, 0.0],
    );
    for i in 0..9 {
        let turn = t * (0.8 + 0.25 * i as f32) + i as f32 * 1.3;
        let flat = 0.18 + 0.78 * hash(i * 17 + 1);
        let color = mix(SKY, SHINE, 0.4 + 0.5 * hash(i * 17 + 2));
        pen.arc(
            center,
            vec2(r * 0.96, r * flat * 0.96),
            [turn, turn + 1.9],
            r * 0.045,
            color,
            [0.0, 0.75],
        );
        pen.arc(
            center,
            vec2(r * flat * 0.96, r * 0.96),
            [-turn, 1.6 - turn],
            r * 0.03,
            color,
            [0.6, 0.0],
        );
    }
    pen.ring(center, r, (r * 0.035).max(3.0), SHINE, 0.85);
    for i in 0..4 {
        let seed = (t * 14.0) as u32 * 13 + i;
        let from = hash(seed) * TAU;
        bolt(
            pen,
            center + polar(from, r * 0.98),
            center + polar(from + 0.55, r * 1.22),
            seed,
            4.0,
            SKY,
            0.8,
        );
    }
}

fn offerings(pen: &mut Pen, center: Vec2, r: f32, half: f32, t: f32, k: f32) {
    for i in 0..quality::count(110) {
        let seed = i as u32 * 19;
        let phase = (hash(seed) + t * (0.45 + 0.5 * hash(seed + 1))).fract();
        let start = vec2((hash(seed + 2) * 2.0 - 1.0) * half, 700.0);
        let bend = vec2(start.x * 0.9, 330.0);
        let end = center + (start - center).normalize_or_zero() * r * 0.9;
        let at = |p: f32| start.lerp(bend, p).lerp(bend.lerp(end, p), p);
        let color = if i % 4 == 0 { [1.0, 0.95, 0.7] } else { SKY };
        let shown = (0.4 + 0.6 * k) * (phase * 6.0).min(1.0);
        pen.stroke(
            at((phase - 0.07).max(0.0)),
            at(phase),
            [0.5, 5.0],
            color,
            [0.0, shown],
        );
        pen.disc(at(phase), vec2(9.0, 9.0), [SHINE, color], [shown, 0.0]);
    }
}
