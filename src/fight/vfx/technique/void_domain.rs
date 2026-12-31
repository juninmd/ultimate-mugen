use super::set::{ramp, Set, Stand};
use super::strokes::{orb, rays};
use crate::fight::vfx::awakening::pen::{hash, polar, Pen};
use crate::fight::vfx::quality;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

pub(super) const LENGTH: f32 = 2.8;
const OPEN: f32 = 0.85;
pub(super) const VIOLET: [f32; 3] = [0.62, 0.45, 1.0];
const PALE: [f32; 3] = [0.8, 0.9, 1.0];
const HOLE: Vec2 = vec2(60.0, 262.0);

pub(super) fn draw(set: &mut Set) {
    let t = set.t;
    if t < OPEN {
        return invoke(set);
    }
    let since = t - OPEN;
    set.sky([0.0, 0.0, 0.03], [0.05, 0.03, 0.17], [0.02, 0.05, 0.16]);
    let (half, wake) = (set.half_wide(), ramp(since, 0.0, 0.5));
    set.light(1.0, |pen| {
        nebula(pen, since);
        stars(pen, since, half);
    });
    set.light(wake, |pen| accretion(pen, t, false));
    set.ink(wake, |pen| {
        pen.disc(HOLE, vec2(124.0, 124.0), [[0.0; 3]; 2], [1.0, 1.0]);
        pen.ring(HOLE, 126.0, 7.0, [0.95, 0.97, 1.0], 1.0);
    });
    set.light(wake, |pen| accretion(pen, t, true));
    if let Some(foe) = set.foe {
        let tremble = if set.calm {
            0.0
        } else {
            (t * 80.0).sin() * 2.0
        };
        let stand = Stand {
            phase: 0.0,
            at: vec2(330.0 + tremble, 640.0),
            tall: 250.0,
            turned: true,
        };
        set.show(
            foe,
            &stand,
            Color::new(0.4, 0.42, 0.62, 1.0),
            Some((PALE, 0.8)),
        );
        set.light(ramp(since, 0.25, 0.6), |pen| {
            knowledge(pen, vec2(330.0, 500.0), since)
        });
    }
    let rise = 1.0 - ramp(since, 0.05, 0.4);
    let stand = Stand {
        phase: 0.72,
        at: vec2(-330.0, 780.0 + 60.0 * rise),
        tall: 560.0,
        turned: false,
    };
    let star = set.star;
    set.show(
        star,
        &stand,
        Color::new(0.78, 0.8, 1.0, 1.0),
        Some((VIOLET, 0.9)),
    );
    set.flash(OPEN, 0.4, [0.9, 0.92, 1.0]);
}

fn invoke(set: &mut Set) {
    let (t, star) = (set.t, set.star);
    let k = ramp(t, 0.0, OPEN);
    set.sky([0.02, 0.02, 0.05], [0.07, 0.06, 0.16], [0.16, 0.12, 0.3]);
    let (stand, tip) = set.close_up(
        star,
        Stand {
            phase: 0.12,
            at: vec2(-60.0, 0.0),
            tall: 760.0 + 50.0 * k,
            turned: false,
        },
        150.0,
    );
    let hand = vec2(tip.x.min(300.0), tip.y.min(420.0));
    set.light(1.0, |pen| {
        rays(pen, hand, 16, 1200.0, t * 0.3, VIOLET, 0.3 * k)
    });
    set.show(
        star,
        &stand,
        Color::new(0.85, 0.85, 1.0, 1.0),
        Some((VIOLET, 0.8)),
    );
    set.light(1.0 - ramp(t, 0.5, 0.7), |pen| {
        orb(pen, hand, 10.0 + 22.0 * k, t, VIOLET, 1.0)
    });
    let r = 1300.0 * ramp(t, 0.42, OPEN).powi(2);
    set.ink(1.0, |pen| {
        pen.disc(hand, vec2(r, r), [[0.0, 0.0, 0.01]; 2], [1.0, 1.0]);
        pen.ring(hand, r, 10.0, PALE, f32::from(u8::from(r > 4.0)));
    });
    set.light(1.0, |pen| pen.ring(hand, r, 60.0, VIOLET, 0.35));
}

fn nebula(pen: &mut Pen, t: f32) {
    let clouds = [
        ([0.35, 0.16, 0.8], -420.0, 180.0, 520.0),
        ([0.1, 0.32, 0.9], 420.0, 330.0, 560.0),
        ([0.75, 0.2, 0.62], 180.0, 90.0, 360.0),
        ([0.12, 0.5, 0.75], -180.0, 560.0, 480.0),
    ];
    for (i, (color, x, y, r)) in clouds.into_iter().enumerate() {
        let drift = vec2((t * 0.5 + i as f32).sin(), (t * 0.4 + i as f32 * 2.0).cos()) * 34.0;
        pen.disc(
            vec2(x, y) + drift,
            vec2(r * 1.3, r * 0.72),
            [color; 2],
            [0.34, 0.0],
        );
    }
}

fn stars(pen: &mut Pen, t: f32, half: f32) {
    for i in 0..quality::count(170) {
        let seed = i as u32 * 13;
        let phase = (hash(seed) + t * (0.2 + 0.5 * hash(seed + 1))).fract();
        let angle = hash(seed + 2) * TAU;
        let near = 140.0 + phase * phase * half * 1.35;
        let long = 3.0 + 130.0 * phase * phase;
        let color = [PALE, VIOLET, [1.0, 1.0, 1.0]][i % 3];
        pen.stroke(
            HOLE + polar(angle, near),
            HOLE + polar(angle, near + long),
            [0.8, 1.4 + 3.4 * phase],
            color,
            [0.0, 0.95 * (phase * 5.0).min(1.0)],
        );
    }
}

fn accretion(pen: &mut Pen, t: f32, front: bool) {
    let span = if front { [0.0, PI] } else { [PI, TAU] };
    for i in 0..7 {
        let k = i as f32 / 6.0;
        let shimmer = 0.8 + 0.2 * (t * 7.0 + i as f32 * 1.7).sin();
        let color = [1.0 - 0.5 * k, 0.92 - 0.42 * k, 1.0];
        pen.arc(
            HOLE,
            vec2(165.0 + 190.0 * k, 26.0 + 40.0 * k),
            span,
            26.0 - 12.0 * k,
            color,
            [(0.85 - 0.6 * k) * shimmer; 2],
        );
    }
    if !front {
        for i in 0..5 {
            let k = i as f32 / 4.0;
            pen.ring(
                HOLE,
                136.0 + 46.0 * k,
                20.0,
                [1.0 - 0.4 * k, 0.9 - 0.4 * k, 1.0],
                0.55 * (1.0 - k),
            );
        }
    }
}

fn knowledge(pen: &mut Pen, head: Vec2, t: f32) {
    for i in 0..quality::count(64) {
        let seed = i as u32 * 29 + 5;
        let phase = (hash(seed) + t * (0.7 + hash(seed + 1))).fract();
        let angle = hash(seed + 2) * TAU;
        let at = head + polar(angle, 30.0 + 330.0 * (1.0 - phase));
        let size = 4.0 + 9.0 * hash(seed + 3);
        let shown = phase.sqrt() * 0.9;
        pen.stroke(
            at - vec2(size, 0.0),
            at + vec2(size, 0.0),
            [2.4; 2],
            PALE,
            [shown; 2],
        );
        if i % 2 == 0 {
            pen.stroke(
                at - vec2(0.0, size),
                at + vec2(0.0, size),
                [2.4; 2],
                PALE,
                [shown; 2],
            );
        } else {
            pen.stroke(
                at + vec2(-size, size * 0.8),
                at + vec2(size * 0.4, size * 0.8),
                [2.0; 2],
                VIOLET,
                [shown; 2],
            );
        }
    }
}
