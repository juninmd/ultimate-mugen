use super::pen::{hash, mix, polar, shade, Pen, WHITE};
use super::pieces::{bolt, flake, ribbon, rock, tongues};
use super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};
use ume_engine::awakening::Aura;

pub(super) fn draw(pen: &mut Pen, sc: &Scene, aura: Aura) {
    match aura {
        Aura::Fire => fire(pen, sc),
        Aura::Ice => ice(pen, sc),
        Aura::Lightning => lightning(pen, sc),
        Aura::Water => water(pen, sc),
        Aura::Earth => earth(pen, sc),
        Aura::Wind => wind(pen, sc),
        Aura::Shadow => shadow(pen, sc),
        Aura::Light => light(pen, sc),
    }
}

fn fire(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    tongues(
        pen,
        sc,
        62.0 * sc.k,
        sc.h * 1.25 * sc.k,
        6.0,
        [sc.accent, sc.main],
        0.75,
    );
    tongues(
        pen,
        sc,
        36.0 * sc.k,
        sc.h * 0.8 * sc.k,
        8.5,
        [WHITE, sc.accent],
        0.7,
    );
}

fn ice(pen: &mut Pen, sc: &Scene) {
    let count = 9;
    for i in 0..count {
        let seed = i as u32 * 71 + 5;
        let front = i % 3 == 2;
        if front != sc.front {
            continue;
        }
        let u = i as f32 / (count - 1) as f32 * 2.0 - 1.0;
        let base = vec2(u * 40.0 * sc.k, if front { 3.0 } else { -1.0 });
        let tall = (if front {
            12.0
        } else {
            22.0 + 34.0 * hash(seed) * (1.1 - u.abs())
        }) * sc.k
            * sc.grow;
        let tip = base + vec2(u * tall * 0.5, -tall);
        pen.blade(
            base,
            tip,
            7.0 + 5.0 * hash(seed ^ 9),
            [mix(sc.main, WHITE, 0.55), shade(sc.main, 0.75)],
            0.8,
        );
    }
    if sc.front {
        return;
    }
    pen.disc(
        vec2(0.0, -2.0),
        vec2(58.0 * sc.k, 9.0),
        [mix(sc.main, WHITE, 0.6), sc.main],
        [0.5, 0.0],
    );
    for i in 0..14u32 {
        let fall = (sc.t * (0.22 + 0.2 * hash(i)) + hash(i ^ 77)).fract();
        let x = (hash(i ^ 31) - 0.5) * 110.0 + (sc.t * 1.3 + i as f32).sin() * 6.0;
        let at = vec2(x, -sc.h * 1.5 * (1.0 - fall));
        flake(
            pen,
            at,
            2.0 + 1.6 * hash(i ^ 3),
            sc.t + i as f32,
            sc.accent,
            (fall * PI).sin() * 0.9,
        );
    }
}

fn lightning(pen: &mut Pen, sc: &Scene) {
    let tick = (sc.t * 15.0) as u32;
    let bolts = sc.count(if sc.front { 3 } else { 9 });
    for b in 0..bolts as u32 {
        let seed = tick
            .wrapping_mul(131)
            .wrapping_add(b * 977 + u32::from(sc.front) * 7);
        if hash(seed ^ 0xA5) < 0.25 {
            continue;
        }
        let angle = hash(seed) * TAU;
        let from = sc.chest() + vec2(angle.cos() * 14.0, angle.sin() * sc.h * 0.35);
        let reach = 1.0 + hash(seed ^ 0x33) * 0.9;
        let to = sc.chest() + vec2(angle.cos() * 40.0, angle.sin() * sc.h * 0.62) * reach * sc.k;
        bolt(
            pen,
            from,
            vec2(to.x, to.y.min(0.0)),
            seed,
            1.7,
            [sc.main, WHITE],
            0.95,
        );
    }
    if sc.front {
        return;
    }
    pen.disc(
        sc.chest(),
        vec2(44.0, sc.h * 0.75) * sc.k,
        [sc.main, sc.main],
        [0.42 + 0.12 * (sc.t * 23.0).sin(), 0.0],
    );
    for b in 0..4u32 {
        let seed = tick.wrapping_mul(17).wrapping_add(b * 311);
        let x = (hash(seed) - 0.5) * 120.0 * sc.k;
        bolt(
            pen,
            vec2(x * 0.2, 0.0),
            vec2(x, 1.0),
            seed,
            1.2,
            [sc.main, sc.accent],
            0.8,
        );
    }
}

fn water(pen: &mut Pen, sc: &Scene) {
    let deep = shade(sc.main, 0.8);
    for i in 0..2 {
        let phase = sc.t * 3.4 + i as f32 * PI;
        ribbon(
            pen,
            sc,
            phase,
            1.7,
            [44.0 * sc.k, 20.0 * sc.k],
            [-2.0, -sc.h * 1.2 * sc.grow],
            9.0,
            [deep, sc.accent],
            0.85,
        );
    }
    if sc.front {
        for i in 0..7u32 {
            let life = (sc.t * 1.1 + hash(i)).fract();
            let x = (hash(i ^ 12) - 0.5) * 90.0 * (0.6 + life * 0.6);
            let y = -34.0 * (life * PI).sin() * (0.5 + hash(i ^ 5));
            pen.disc(vec2(x, y), vec2(1.8, 2.4), [WHITE, sc.accent], [0.9, 0.5]);
        }
        return;
    }
    for i in 0..3 {
        let life = (sc.t * 0.7 + i as f32 / 3.0).fract();
        let r = 18.0 + 60.0 * life * sc.k;
        pen.arc(
            vec2(0.0, 0.0),
            vec2(r, r * 0.17),
            [0.0, TAU],
            2.2 * (1.0 - life) + 0.4,
            sc.accent,
            [(1.0 - life) * 0.8; 2],
        );
    }
    pen.disc(
        vec2(0.0, -sc.h * 0.35),
        vec2(38.0, sc.h * 0.7) * sc.k,
        [sc.main, deep],
        [0.3, 0.0],
    );
}

fn earth(pen: &mut Pen, sc: &Scene) {
    let count = 9;
    for i in 0..count {
        let angle = sc.t * 0.9 + i as f32 * TAU / count as f32;
        if (angle.sin() > 0.0) != sc.front {
            continue;
        }
        let seed = i as u32 * 131 + 3;
        let lift = sc.h * (0.12 + 0.95 * hash(seed)) * sc.grow;
        let r = (40.0 + 16.0 * hash(seed ^ 4)) * sc.k;
        let at = vec2(
            angle.cos() * r,
            -lift + angle.sin() * 6.0 + (sc.t * 1.7 + i as f32).sin() * 3.0,
        );
        rock(
            pen,
            at,
            3.4 + 4.6 * hash(seed ^ 8),
            sc.t * (hash(seed ^ 2) - 0.5) * 2.4,
            seed,
            sc,
            1.0,
        );
    }
    if sc.front {
        return;
    }
    for i in 0..6 {
        let u = i as f32 / 5.0 * 2.0 - 1.0;
        let tall = (15.0 + 13.0 * hash(i as u32 ^ 91)) * sc.grow * sc.k;
        let base = vec2(u * 50.0 * sc.k, 2.0);
        let top = base + vec2(u * tall * 0.45, -tall);
        let stone = mix(sc.main, [0.36, 0.28, 0.22], 0.7);
        pen.quad(
            [
                base - vec2(7.0, 0.0),
                base + vec2(7.0, 0.0),
                top + vec2(4.0, 2.0),
                top - vec2(5.0, 0.0),
            ],
            [
                shade(stone, 0.6),
                shade(stone, 0.6),
                stone,
                shade(stone, 1.35),
            ],
            [1.0; 4],
        );
    }
    pen.disc(
        vec2(0.0, 0.0),
        vec2(64.0 * sc.k, 9.0),
        [sc.accent, sc.main],
        [0.6, 0.0],
    );
}

fn wind(pen: &mut Pen, sc: &Scene) {
    let bright = mix(sc.main, WHITE, 0.5);
    for i in 0..4 {
        let phase = sc.t * (6.5 + i as f32 * 0.8) + i as f32 * 1.7;
        let low = -sc.h * (0.04 + 0.2 * i as f32);
        ribbon(
            pen,
            sc,
            phase,
            1.15,
            [22.0 * sc.k + i as f32 * 6.0, 34.0 * sc.k + i as f32 * 7.0],
            [low, low - sc.h * 0.5],
            4.6,
            [bright, WHITE],
            0.75,
        );
    }
    if sc.front {
        return;
    }
    for i in 0..8u32 {
        let life = (sc.t * (0.9 + 0.5 * hash(i)) + hash(i ^ 40)).fract();
        let y = -sc.h * 1.3 * hash(i ^ 21);
        let x = (life * 2.0 - 1.0) * 78.0 * sc.facing;
        let fade = (life * PI).sin() * 0.6;
        pen.stroke(
            vec2(x - 22.0 * sc.facing, y + 2.0),
            vec2(x, y),
            [0.2, 1.7],
            sc.accent,
            [0.0, fade],
        );
    }
}

fn shadow(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        return;
    }
    let ink = shade(sc.main, 0.12);
    tongues(
        pen,
        sc,
        72.0 * sc.k,
        sc.h * 1.4 * sc.k,
        3.2,
        [sc.main, sc.main],
        0.55,
    );
    tongues(
        pen,
        sc,
        60.0 * sc.k,
        sc.h * 1.22 * sc.k,
        3.2,
        [ink, ink],
        0.85,
    );
    for i in 0..12u32 {
        let life = (sc.t * (0.5 + 0.4 * hash(i)) + hash(i ^ 60)).fract();
        let angle = hash(i ^ 14) * TAU + life * 1.4;
        let far = sc.chest() + polar(angle, 78.0 * (1.0 - life) * sc.k);
        let near = sc.chest() + polar(angle + 0.12, 78.0 * (1.0 - life) * sc.k + 11.0);
        pen.stroke(
            near,
            far,
            [0.2, 2.2],
            sc.accent,
            [0.0, (life * PI).sin() * 0.85],
        );
    }
    pen.disc(
        vec2(0.0, 0.0),
        vec2(66.0 * sc.k, 10.0),
        [ink, sc.main],
        [0.85, 0.0],
    );
}

fn light(pen: &mut Pen, sc: &Scene) {
    if sc.front {
        for i in 0..6u32 {
            let life = (sc.t * (0.5 + 0.3 * hash(i)) + hash(i ^ 18)).fract();
            let at = vec2((hash(i ^ 71) - 0.5) * 70.0, -sc.h * 1.3 * life);
            let r = 2.6 * (life * PI).sin();
            pen.fan(
                &[
                    at - vec2(0.0, r * 2.0),
                    at + vec2(r * 0.6, 0.0),
                    at + vec2(0.0, r * 2.0),
                    at - vec2(r * 0.6, 0.0),
                ],
                WHITE,
                0.9,
            );
        }
        return;
    }
    pen.disc(
        sc.chest(),
        vec2(58.0, sc.h * 0.95) * sc.k,
        [sc.accent, sc.main],
        [0.6, 0.0],
    );
    for i in 0..9 {
        let u = i as f32 / 8.0 * 2.0 - 1.0;
        let glow = 0.35 + 0.3 * (sc.t * 2.2 + i as f32 * 2.1).sin();
        let x = u * 34.0 * sc.k;
        let tall = sc.h * (1.7 - u.abs() * 0.8) * sc.k;
        pen.quad(
            [
                vec2(x - 3.0, 0.0),
                vec2(x + 3.0, 0.0),
                vec2(x * 1.35 + 5.0, -tall),
                vec2(x * 1.35 - 5.0, -tall),
            ],
            [sc.accent, sc.accent, sc.main, sc.main],
            [glow, glow, 0.0, 0.0],
        );
    }
}
