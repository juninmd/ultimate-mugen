use super::set::{ramp, Set, Stand, FLOOR};
use super::strokes::{bolt, flame, gather, motes, rays, rocks, waves};
use crate::fight::vfx::awakening::pen::{hash, polar};
use crate::gfx::*;
use std::f32::consts::TAU;

pub(super) const LENGTH: f32 = 3.0;
const BLAST: f32 = 1.3;
const ASHES: f32 = 2.35;
pub(super) const GOLD: [f32; 3] = [1.0, 0.86, 0.36];
const HEART: Vec2 = vec2(0.0, 400.0);

pub(super) fn draw(set: &mut Set) {
    let (t, half, star) = (set.t, set.half_wide(), set.star);
    if t < BLAST {
        let k = ramp(t, 0.0, BLAST);
        set.quake = 2.0 + 10.0 * k;
        set.sky(
            [0.03, 0.02, 0.06],
            [0.2, 0.1, 0.12],
            [0.55 + 0.3 * k, 0.32 + 0.2 * k, 0.12],
        );
        set.light(1.0, |pen| {
            rays(pen, HEART, 20, 1300.0, t * 0.3, GOLD, 0.15 + 0.5 * k);
            gather(pen, HEART, 46, [820.0, 60.0], t * 1.3, GOLD, 0.8);
        });
        set.ink(1.0, |pen| rocks(pen, 700.0, half, 40, t * 1.3, GOLD, 0.95));
        set.light(1.0, |pen| {
            flame(
                pen,
                vec2(0.0, FLOOR + 20.0),
                190.0 + 80.0 * k,
                560.0 + 110.0 * k,
                t,
                [GOLD, [1.0, 0.98, 0.8]],
                0.65 + 0.3 * k,
            )
        });
        let stand = Stand {
            phase: 0.1 + 0.25 * k,
            at: vec2(0.0, FLOOR + 20.0),
            tall: 430.0,
            turned: false,
        };
        set.show(star, &stand, WHITE, Some((GOLD, 0.95)));
        set.light(1.0, |pen| {
            for i in 0..9 {
                let angle = i as f32 * TAU / 9.0 + hash(i * 7) * 0.5;
                let from = HEART + polar(angle, 30.0 + 60.0 * hash(i * 7 + 1));
                let open = ramp(t, 0.3 + 0.09 * i as f32, 0.75 + 0.09 * i as f32);
                let out = from + polar(angle, 900.0 * open);
                pen.stroke(
                    from,
                    out,
                    [6.0, 80.0 * open],
                    [1.0, 0.95, 0.7],
                    [0.95 * open, 0.0],
                );
            }
            for i in 0..3 {
                let seed = (t * 20.0) as u32 * 5 + i;
                bolt(
                    pen,
                    HEART,
                    HEART + polar(hash(seed) * TAU, 340.0),
                    seed,
                    4.0,
                    GOLD,
                    k,
                );
            }
        });
        return;
    }
    let since = t - BLAST;
    if t < ASHES {
        set.quake = 18.0 * (1.0 - since / 1.6).max(0.2);
        set.sky([0.8, 0.5, 0.18], [1.0, 0.82, 0.42], [1.0, 0.93, 0.7]);
        let r = 1500.0 * ramp(since, 0.0, 0.85).sqrt();
        set.light(1.0, |pen| {
            rays(pen, HEART, 30, 1700.0, t * 0.6, [1.0, 0.85, 0.45], 0.38);
            pen.disc(HEART, vec2(r, r), [[1.0; 3], GOLD], [0.45, 0.05]);
        });
        set.ink(1.0, |pen| {
            waves(
                pen,
                vec2(0.0, FLOOR),
                0.24,
                since,
                4,
                1300.0,
                [1.0, 0.6, 0.2],
            );
            rocks(pen, 740.0, half, 46, t * 2.6, [1.0, 0.7, 0.3], 1.0);
        });
        let burnt = 1.0 - ramp(since, 0.45, 1.0);
        let stand = Stand {
            phase: 0.72,
            at: vec2(0.0, FLOOR + 20.0),
            tall: 430.0,
            turned: false,
        };
        if let Some(sprite) = set.place(star, &stand) {
            sprite.contour(12.0 * set.ui.s, Color::new(1.0, 1.0, 1.0, 0.8 * burnt));
        }
        set.shape(
            star,
            &stand,
            Color::new(
                0.16 + 0.8 * (1.0 - burnt),
                0.07 + 0.8 * (1.0 - burnt),
                0.03 + 0.7 * (1.0 - burnt),
                burnt,
            ),
        );
        set.flash(BLAST, 0.4, [1.0, 0.98, 0.9]);
        return;
    }
    let calm = t - ASHES;
    set.sky([0.05, 0.05, 0.1], [0.16, 0.13, 0.17], [0.34, 0.25, 0.2]);
    set.light(1.0, |pen| {
        pen.disc(
            vec2(0.0, 640.0),
            vec2(520.0, 130.0),
            [[1.0, 0.55, 0.22]; 2],
            [0.55, 0.0],
        );
        motes(
            pen,
            vec2(0.0, 360.0),
            vec2(half, 640.0),
            60,
            t * 0.7,
            [[1.0, 0.7, 0.35], GOLD],
            1.0,
        );
    });
    let stand = Stand {
        phase: 0.0,
        at: vec2(0.0, FLOOR + 20.0),
        tall: 430.0,
        turned: false,
    };
    set.shape(
        star,
        &stand,
        Color::new(0.75, 0.66, 0.56, 0.8 * (1.0 - ramp(calm, 0.1, 0.6))),
    );
    set.veil(
        [1.0, 0.95, 0.85],
        if set.soft_flash {
            0.0
        } else {
            0.8 * (1.0 - ramp(calm, 0.0, 0.4))
        },
    );
}
