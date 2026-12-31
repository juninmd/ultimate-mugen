use super::super::naming::Ascent;
use super::super::set::{ramp, Set, FLOOR};
use super::super::strokes::{bolt, gather, motes, rays, rocks, waves};
use super::looks::Look;
use super::BURST;
use crate::fight::vfx::awakening::pen::{hash, mix, polar, Pen, Rgb, WHITE};
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

pub(super) const HEART: Vec2 = vec2(0.0, 400.0);
const BLUE_SPARK: Rgb = [0.45, 0.75, 1.0];
const MOON: Vec2 = vec2(250.0, 220.0);

pub(super) fn behind(set: &Set, ascent: Ascent, look: &Look, k: f32) {
    let (t, since, half) = (set.t, set.t - BURST, set.half_wide());
    let awake = since >= 0.0;
    match ascent {
        Ascent::Primal => {
            let near = 1.0 + 0.16 * ramp(t, 0.0, set.length);
            set.light(1.0, |pen| {
                let glow = if awake {
                    [1.0, 0.36, 0.26]
                } else {
                    [0.95, 0.8, 0.72]
                };
                pen.disc(MOON, vec2(560.0, 560.0) * near, [glow; 2], [0.42, 0.0]);
            });
            set.ink(1.0, |pen| {
                moon(
                    pen,
                    near,
                    if awake {
                        [0.86, 0.2, 0.16]
                    } else {
                        [0.96, 0.92, 0.82]
                    },
                )
            });
        }
        Ascent::Divine => set.light(1.0, |pen| circle_of_five(pen, look, t, k, since)),
        Ascent::Instinct => set.light(1.0, |pen| {
            for i in 0..5 {
                let phase = (t * 0.55 + i as f32 / 5.0).fract();
                pen.arc(
                    vec2(0.0, FLOOR),
                    vec2(1000.0 * phase, 150.0 * phase),
                    [0.0, TAU],
                    5.0,
                    look.hue,
                    [(1.0 - phase) * 0.75; 2],
                );
            }
            if awake {
                pen.disc(HEART, vec2(520.0, 520.0), [[0.62, 0.7, 1.0]; 2], [0.5, 0.0]);
            }
        }),
        Ascent::Ego => set.ink(1.0, |pen| {
            broken_ground(pen, look, half, ramp(t, 0.2, BURST), t)
        }),
        Ascent::Branded => set.light(ramp(t, 0.15, 0.55), |pen| brand(pen, look, t, awake)),
        _ => {}
    }
    if ascent != Ascent::Instinct {
        let reach = if awake { 0.5 } else { 0.1 + 0.25 * k };
        set.light(1.0, |pen| {
            rays(pen, HEART, 26, 1450.0, t * 0.3, look.hue, reach)
        });
    }
}

pub(super) fn before(set: &Set, ascent: Ascent, look: &Look, k: f32) {
    let (t, half) = (set.t, set.half_wide());
    if ascent == Ascent::Instinct {
        return set.light(1.0, |pen| {
            motes(
                pen,
                vec2(0.0, 360.0),
                vec2(half, 700.0),
                40,
                t * 0.4,
                [look.hue, WHITE],
                0.8 * k,
            )
        });
    }
    set.light(1.0, |pen| {
        gather(
            pen,
            HEART,
            44,
            [820.0, 90.0],
            t * 1.3,
            look.hue,
            0.75 * k + 0.2,
        );
        let strikes = match ascent {
            Ascent::Sparking => 6,
            Ascent::Unbound | Ascent::Branded => 4,
            Ascent::Divine => 0,
            _ => 2,
        };
        let color = if ascent == Ascent::Sparking {
            BLUE_SPARK
        } else {
            look.hue
        };
        sparks(pen, strikes, t, 220.0 + 180.0 * k, color, k);
    });
    set.ink(1.0, |pen| {
        rocks(pen, 700.0, half, 34, t * (1.0 + 0.3 * k), look.hue, k)
    });
    if ascent == Ascent::Unbound {
        set.light(k * k, |pen| pillar(pen, look, 110.0 + 190.0 * k, t));
    }
}

pub(super) fn front(set: &Set, ascent: Ascent, look: &Look) {
    let (t, half, since) = (set.t, set.half_wide(), set.t - BURST);
    set.light(1.0, |pen| {
        waves(pen, HEART, 1.0, since, 3, 1000.0, look.core);
        waves(pen, vec2(0.0, FLOOR), 0.2, since, 3, 1100.0, look.hue);
        motes(
            pen,
            vec2(0.0, 380.0),
            vec2(460.0, 620.0),
            46,
            t * 1.3,
            [look.hue, look.core],
            1.0,
        );
        match ascent {
            Ascent::Sparking => sparks(pen, 6, t, 330.0, BLUE_SPARK, 1.0),
            Ascent::Unbound => sparks(pen, 4, t, 360.0, BLUE_SPARK, 0.9),
            Ascent::Branded => sparks(pen, 5, t, 340.0, [1.0, 0.35, 0.65], 0.9),
            Ascent::Ego => sparks(pen, 5, t, 380.0, look.hue, 1.0),
            Ascent::Instinct => silver_threads(pen, look, t),
            _ => {}
        }
    });
    match ascent {
        Ascent::Azure => set.ink(1.0, |pen| shards(pen, look, since)),
        Ascent::Ego | Ascent::Unbound => set.ink(1.0, |pen| {
            rocks(pen, 740.0, half, 40, t * 2.0, look.hue, 1.0)
        }),
        Ascent::Instinct => {}
        _ => set.ink(1.0, |pen| {
            rocks(pen, 720.0, half, 18, t * 1.4, look.hue, 0.8)
        }),
    }
}

fn sparks(pen: &mut Pen, n: u32, t: f32, reach: f32, color: Rgb, alpha: f32) {
    for i in 0..n {
        let seed = (t * 16.0) as u32 * 23 + i * 5;
        let from = HEART + vec2((hash(seed) - 0.5) * 200.0, (hash(seed + 1) - 0.5) * 380.0);
        let to = from + polar(hash(seed + 2) * TAU, reach * (0.5 + 0.7 * hash(seed + 3)));
        bolt(pen, from, to, seed, 4.2, color, alpha);
    }
}

fn moon(pen: &mut Pen, near: f32, tone: Rgb) {
    let r = 205.0 * near;
    pen.disc(
        MOON,
        vec2(r, r),
        [tone, mix(tone, [0.4, 0.1, 0.1], 0.28)],
        [1.0, 1.0],
    );
    for i in 0..9u32 {
        let at = MOON + polar(hash(i * 3 + 1) * TAU, r * 0.78 * hash(i * 3 + 2).sqrt());
        let size = r * (0.05 + 0.13 * hash(i * 3 + 3));
        pen.disc(
            at,
            vec2(size, size * 0.9),
            [mix(tone, [0.45, 0.25, 0.25], 0.45); 2],
            [0.55, 0.3],
        );
    }
}

fn circle_of_five(pen: &mut Pen, look: &Look, t: f32, k: f32, since: f32) {
    let open = 1.0 + 1.6 * ramp(since, 0.0, 0.5);
    let shown = 1.0 - ramp(since, 0.25, 0.7);
    let radii = vec2(430.0, 300.0) * open * (1.12 - 0.12 * k);
    for i in 0..5 {
        let angle = -PI * 0.5 + i as f32 * TAU / 5.0 + t * 0.9;
        let at = HEART + vec2(angle.cos(), angle.sin()) * radii;
        pen.stroke(
            at,
            HEART,
            [34.0, 6.0],
            look.hue,
            [0.75 * k * shown, 0.1 * k * shown],
        );
        pen.disc(
            at,
            vec2(120.0, 120.0),
            [look.hue; 2],
            [0.8 * k * shown, 0.0],
        );
        pen.disc(
            at,
            vec2(34.0, 34.0),
            [WHITE, look.core],
            [k * shown, 0.7 * k * shown],
        );
    }
    pen.arc(
        HEART,
        radii,
        [0.0, TAU],
        6.0,
        look.core,
        [0.6 * k * shown; 2],
    );
    if since > 0.0 {
        for i in 0..22 {
            let turn = i as f32 * TAU / 22.0 + t * 1.2;
            let ring = vec2(420.0, 300.0) * (1.0 + 0.05 * (t * 9.0 + i as f32).sin());
            let at = HEART + vec2(turn.cos(), turn.sin()) * ring;
            pen.disc(
                at,
                vec2(74.0, 100.0),
                [look.core, look.hue],
                [0.42 * ramp(since, 0.1, 0.5), 0.0],
            );
        }
    }
}

fn brand(pen: &mut Pen, look: &Look, t: f32, awake: bool) {
    let grow = if awake { 1.12 } else { 1.0 };
    let points = [
        (-250.0, 240.0),
        (-215.0, -190.0),
        (0.0, 60.0),
        (215.0, -190.0),
        (250.0, 240.0),
    ]
    .map(|(x, y)| vec2(0.0, 290.0) + vec2(x, y) * grow);
    let beat = 0.75 + 0.25 * (t * 14.0).sin();
    for (width, color, alpha) in [
        (120.0, look.hue, 0.22 * beat),
        (62.0, look.hue, 0.55 * beat),
        (22.0, look.core, 0.95),
    ] {
        pen.path(&points, width, color, alpha);
        for point in points {
            pen.disc(
                point,
                vec2(width, width) * 0.5,
                [color; 2],
                [alpha, alpha * 0.8],
            );
        }
    }
}

fn broken_ground(pen: &mut Pen, look: &Look, half: f32, k: f32, t: f32) {
    for i in 0..14u32 {
        let x = -half + (i as f32 + 0.5) * half / 7.0;
        let tall = (70.0 + 190.0 * hash(i * 3)) * k;
        let lean = (hash(i * 3 + 1) - 0.5) * 90.0;
        let lift = 10.0 * (t * 2.0 + i as f32).sin() * k;
        let base = 640.0 + lift;
        let points = [
            vec2(x - 70.0, base + 90.0),
            vec2(x + lean - 26.0, base - tall),
            vec2(x + lean + 34.0, base - tall * 0.82),
            vec2(x + 74.0, base + 90.0),
        ];
        pen.fan(&points, [0.07, 0.02, 0.1], k);
        pen.path(&points[..3], 3.0, look.hue, 0.8 * k);
    }
}

fn pillar(pen: &mut Pen, look: &Look, wide: f32, t: f32) {
    for (grow, color, alpha) in [
        (1.6, look.hue, 0.28),
        (1.0, look.hue, 0.45),
        (0.45, look.core, 0.6),
    ] {
        let half = wide * grow * (1.0 + 0.04 * (t * 40.0).sin());
        for side in [-1.0, 1.0] {
            pen.quad(
                [
                    vec2(0.0, -400.0),
                    vec2(side * half, -400.0),
                    vec2(side * half, 720.0),
                    vec2(0.0, 720.0),
                ],
                [color; 4],
                [alpha, 0.0, 0.0, alpha],
            );
        }
    }
}

fn shards(pen: &mut Pen, look: &Look, since: f32) {
    const GOLD: Rgb = [1.0, 0.82, 0.28];
    let shown = 1.0 - ramp(since, 0.45, 0.95);
    for i in 0..44u32 {
        let angle = hash(i * 5) * TAU;
        let far = 60.0 + (420.0 + 700.0 * hash(i * 5 + 1)) * ramp(since, 0.0, 0.9);
        let at = HEART + polar(angle, far) + vec2(0.0, 260.0 * since * since);
        let size = 9.0 + 30.0 * hash(i * 5 + 2);
        let turn = angle + since * 6.0 * (hash(i * 5 + 3) - 0.5);
        let points = [
            at + polar(turn, size),
            at + polar(turn + 2.2, size * 0.6),
            at + polar(turn + 3.7, size * 0.8),
        ];
        pen.fan(
            &points,
            if i % 3 == 0 { look.core } else { GOLD },
            shown * 0.9,
        );
    }
}

fn silver_threads(pen: &mut Pen, look: &Look, t: f32) {
    for i in 0..9u32 {
        let phase = t * (0.9 + 0.5 * hash(i * 7)) + i as f32;
        let wide = 170.0 + 130.0 * hash(i * 7 + 1);
        let points: [Vec2; 25] = std::array::from_fn(|j| {
            let v = j as f32 / 24.0;
            vec2(
                (phase + v * 5.0).sin() * wide * (1.0 - 0.45 * v),
                FLOOR - v * 640.0,
            )
        });
        pen.path(&points, 7.0, look.hue, 0.16);
        pen.path(&points, 2.2, look.core, 0.6);
    }
}
