use super::set::{bump, ramp, Set, Stand, FLOOR};
use super::strokes::{beam, bolt, dashes, gather, orb, rays, rocks, waves, Beam};
use super::title;
use crate::gfx::*;

pub(super) const LENGTH: f32 = 2.4;
const FIRE: f32 = 1.3;
const SPOKEN: [(&str, f32); 4] = [("KA", 0.12), ("ME", 0.4), ("HA", 0.68), ("ME", 0.96)];
const BLUE: [f32; 3] = [0.25, 0.68, 1.0];
const RED: [f32; 3] = [1.0, 0.22, 0.16];

pub(super) fn color(crimson: bool) -> [f32; 3] {
    if crimson {
        RED
    } else {
        BLUE
    }
}

pub(super) fn draw(set: &mut Set) {
    let (t, half, hue, star) = (set.t, set.half_wide(), color(set.crimson), set.star);
    let dark = hue.map(|v| v * 0.2);
    set.sky([0.01, 0.01, 0.05], dark, hue.map(|v| v * 0.42));
    if t < FIRE {
        let k = ramp(t, 0.0, FIRE);
        set.quake = 1.0 + 5.0 * k;
        let hands = vec2(-120.0, 430.0);
        let feet = vec2(40.0, 868.0);
        set.light(1.0, |pen| {
            rays(pen, hands, 18, 1100.0, t * 0.5, hue, 0.12 + 0.3 * k);
            gather(pen, hands, 60, [760.0, 40.0], t * 1.5, hue, 0.95);
        });
        set.ink(1.0, |pen| rocks(pen, 700.0, half, 26, t, hue, 0.9));
        set.show(
            star,
            &Stand {
                phase: 0.04 + 0.12 * k,
                at: feet,
                tall: 640.0 + 40.0 * k,
                turned: false,
            },
            WHITE,
            Some((hue, 0.35 + 0.5 * k)),
        );
        set.light(1.0, |pen| {
            orb(pen, hands, 14.0 + 74.0 * k, t, hue, 1.0);
            for i in 0..3 {
                let seed = (t * 18.0) as u32 * 7 + i;
                let angle = crate::fight::vfx::awakening::pen::hash(seed) * std::f32::consts::TAU;
                bolt(
                    pen,
                    hands,
                    hands + vec2(angle.cos(), angle.sin()) * (120.0 + 190.0 * k),
                    seed,
                    4.0,
                    hue,
                    0.8 * k,
                );
            }
        });
        title::syllables(set, &SPOKEN, hue, FIRE);
        return;
    }
    let since = t - FIRE;
    set.quake = 13.0 * (1.0 - since / 1.4).max(0.25);
    let muzzle = vec2(-255.0, 415.0);
    let head = muzzle.x + (half + 700.0) * ramp(since, 0.0, 0.16) * 1.4;
    set.light(1.0, |pen| {
        rays(pen, muzzle, 22, 1500.0, t * 0.7, hue, 0.4);
        dashes(pen, [70.0, 650.0], half, 46, t, hue, 0.6);
    });
    set.shadow(vec2(-430.0, FLOOR), 190.0);
    set.show(
        star,
        &Stand {
            phase: 0.6 + 0.25 * ramp(since, 0.0, 0.8),
            at: vec2(-430.0 - 18.0 * bump(since, 0.05, 0.2), FLOOR),
            tall: 400.0,
            turned: false,
        },
        WHITE,
        Some((hue, 0.9)),
    );
    set.light(1.0, |pen| {
        let thick = 86.0 * ramp(since, 0.0, 0.12) + 34.0 * ramp(since, 0.2, 0.9);
        beam(
            pen,
            &Beam {
                from: muzzle,
                to: head,
                half: thick,
                wobble: 0.08,
            },
            t,
            hue,
            1.0,
        );
        for i in 0..4 {
            let x = muzzle.x + 130.0 + ((since * 1500.0 + i as f32 * 380.0) % 1500.0);
            if x < head {
                pen.arc(
                    vec2(x, muzzle.y),
                    vec2(34.0, thick * 1.7),
                    [0.0, std::f32::consts::TAU],
                    7.0,
                    [0.85, 0.95, 1.0],
                    [0.55; 2],
                );
            }
        }
        orb(pen, muzzle, thick * 0.95, t, hue, 1.0);
        waves(pen, muzzle, 1.0, since, 3, 640.0, hue);
    });
    set.ink(1.0, |pen| rocks(pen, 700.0, half, 30, t * 1.6, hue, 0.9));
    set.flash(FIRE, 0.3, [0.92, 0.97, 1.0]);
}
