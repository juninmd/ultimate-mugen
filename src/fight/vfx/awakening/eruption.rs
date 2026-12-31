use super::pen::{hash, mix, polar, shade, Pen, Rgb, WHITE};
use super::pieces::{bolt, rock};
use super::Scene;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};
use ume_engine::awakening::Aura;

const SKY: f32 = -600.0;

pub(super) fn draw(pen: &mut Pen, sc: &Scene, aura: Aura, progress: f32) {
    let fade = (1.0 - progress).powf(0.6) * (progress * 11.0).min(1.0);
    match aura {
        Aura::Fire => blaze(pen, sc, progress, fade),
        Aura::Ice => spires(pen, sc, progress, fade),
        Aura::Lightning => thunder(pen, sc, progress, fade),
        Aura::Water => geyser(pen, sc, progress, fade),
        Aura::Earth => upheaval(pen, sc, progress, fade),
        Aura::Wind => funnel(pen, sc, progress, fade),
        Aura::Shadow => column(
            pen,
            sc.main,
            shade(sc.main, 0.08),
            38.0 * (1.0 - progress * 0.5),
            fade * 0.95,
        ),
        Aura::Light => column(
            pen,
            sc.main,
            WHITE,
            30.0 * (1.0 - progress * 0.4),
            fade * 0.75,
        ),
    }
}

fn column(pen: &mut Pen, edge: Rgb, core: Rgb, half: f32, alpha: f32) {
    for side in [-1.0f32, 1.0] {
        let (inner, outer) = (side * half * 0.62, side * half);
        pen.quad(
            [
                vec2(0.0, 0.0),
                vec2(inner, 0.0),
                vec2(inner, SKY),
                vec2(0.0, SKY),
            ],
            [core; 4],
            [alpha; 4],
        );
        pen.quad(
            [
                vec2(inner, 0.0),
                vec2(outer, 0.0),
                vec2(outer, SKY),
                vec2(inner, SKY),
            ],
            [edge; 4],
            [alpha, alpha * 0.8, alpha * 0.8, alpha],
        );
        pen.quad(
            [
                vec2(outer, 0.0),
                vec2(outer * 1.6, 0.0),
                vec2(outer * 1.6, SKY),
                vec2(outer, SKY),
            ],
            [edge; 4],
            [alpha * 0.6, 0.0, 0.0, alpha * 0.6],
        );
    }
}

fn blaze(pen: &mut Pen, sc: &Scene, progress: f32, fade: f32) {
    for i in 0..9 {
        let u = i as f32 / 8.0 * 2.0 - 1.0;
        let lick = (sc.t * 14.0 + i as f32 * 2.2).sin();
        let tall = sc.h * (3.4 - u.abs() * 1.8 + lick * 0.35) * (0.3 + progress.min(0.3) * 2.4);
        let x = u * 40.0;
        pen.tri(
            [
                vec2(x - 13.0, 2.0),
                vec2(x + 13.0, 2.0),
                vec2(x * 0.6 + lick * 9.0, -tall),
            ],
            [sc.accent, sc.accent, sc.main],
            [fade, fade, 0.0],
        );
    }
    column(pen, sc.main, sc.accent, 13.0 * (1.0 - progress), fade * 0.5);
}

fn spires(pen: &mut Pen, sc: &Scene, progress: f32, fade: f32) {
    let rise = (progress * 7.0).min(1.0);
    for i in 0..13 {
        let u = i as f32 / 12.0 * 2.0 - 1.0;
        let tall = sc.h * (0.45 + 0.75 * hash(i as u32 ^ 51)) * (1.2 - u.abs() * 0.6) * rise;
        let base = vec2(u * 78.0, 3.0);
        pen.blade(
            base,
            base + vec2(u * tall * 0.55, -tall),
            17.0,
            [mix(sc.accent, WHITE, 0.6), shade(sc.main, 0.8)],
            fade,
        );
    }
}

fn thunder(pen: &mut Pen, sc: &Scene, progress: f32, fade: f32) {
    let tick = (sc.t * 18.0) as u32;
    for i in 0..4u32 {
        let seed = tick.wrapping_mul(73).wrapping_add(i * 191);
        let foot = vec2((i as f32 - 1.5) * 44.0 * (1.0 - progress * 0.4), 0.0);
        bolt(
            pen,
            vec2(foot.x + (hash(seed) - 0.5) * 90.0, SKY),
            foot,
            seed,
            4.6,
            [sc.main, WHITE],
            fade,
        );
        pen.disc(foot, vec2(26.0, 7.0), [WHITE, sc.main], [fade, 0.0]);
    }
}

fn geyser(pen: &mut Pen, sc: &Scene, progress: f32, fade: f32) {
    let tall = sc.h * 2.7 * (progress * PI).sin().max(0.2);
    let deep = shade(sc.main, 0.75);
    for i in 0..10 {
        let u = i as f32 / 10.0;
        let (low, high) = (-tall * u, -tall * (u + 0.1));
        let wave = |v: f32| (sc.t * 12.0 - v * 9.0).sin() * 5.0 * v;
        let wide = |v: f32| 21.0 + 24.0 * v * v;
        let (a, b, v) = (wave(u), wave(u + 0.1), u + 0.1);
        pen.quad(
            [
                vec2(a - wide(u), low),
                vec2(a, low),
                vec2(b, high),
                vec2(b - wide(v), high),
            ],
            [deep, sc.main, sc.main, deep],
            [fade * 0.9; 4],
        );
        pen.quad(
            [
                vec2(a, low),
                vec2(a + wide(u), low),
                vec2(b + wide(v), high),
                vec2(b, high),
            ],
            [sc.accent, deep, deep, sc.accent],
            [fade * 0.9; 4],
        );
    }
    for i in 0..14u32 {
        let lean = i as f32 / 13.0 * 2.0 - 1.0;
        let life = (progress * 2.2 + hash(i) * 0.5).fract();
        let at = vec2(
            lean * 105.0 * life,
            -tall * (1.0 - life * life) - 16.0 * (life * PI).sin(),
        );
        pen.disc(
            at,
            vec2(4.4, 5.6) * (0.6 + 0.6 * hash(i ^ 3)),
            [WHITE, sc.accent],
            [fade, fade * 0.6],
        );
    }
}

fn upheaval(pen: &mut Pen, sc: &Scene, progress: f32, fade: f32) {
    let rise = (progress * 6.0).min(1.0);
    for i in 0..9 {
        let u = i as f32 / 8.0 * 2.0 - 1.0;
        let tall = sc.h * (0.3 + 0.5 * hash(i as u32 ^ 23)) * rise * (0.6 + 0.6 * u.abs());
        let base = vec2(u * 86.0, 4.0);
        let top = base + vec2(u * tall * 0.4, -tall);
        let stone = mix(sc.main, [0.36, 0.28, 0.22], 0.62);
        pen.quad(
            [base - vec2(13.0, 0.0), base, top, top - vec2(10.0, -5.0)],
            [shade(stone, 0.6), shade(stone, 0.6), stone, stone],
            [fade; 4],
        );
        pen.quad(
            [base, base + vec2(13.0, 0.0), top + vec2(8.0, 4.0), top],
            [
                shade(stone, 0.9),
                shade(stone, 0.9),
                shade(stone, 1.5),
                shade(stone, 1.5),
            ],
            [fade; 4],
        );
        pen.stroke(base, top, [2.6, 0.8], sc.accent, [fade; 2]);
    }
    for i in 0..8u32 {
        let angle = PI + PI * (i as f32 + 0.5) / 8.0;
        let at = polar(angle, 40.0 + 130.0 * progress) + vec2(0.0, 90.0 * progress * progress);
        rock(pen, at, 7.0, sc.t * 5.0 + i as f32, i * 7 + 1, sc, fade);
    }
}

fn funnel(pen: &mut Pen, sc: &Scene, progress: f32, fade: f32) {
    let bright = mix(sc.main, WHITE, 0.45);
    for i in 0..16 {
        let u = i as f32 / 15.0;
        let wide = (12.0 + 84.0 * u.powf(1.25)) * (0.5 + progress);
        let c = vec2((sc.t * 7.0 + u * 7.0).sin() * 9.0 * u, -sc.h * 3.0 * u);
        let start = sc.t * (17.0 - 7.0 * u) + i as f32 * 1.3;
        pen.arc(
            c,
            vec2(wide, wide * 0.24),
            [start, start + TAU * 0.62],
            5.0 + 3.0 * u,
            if i % 2 == 0 { bright } else { sc.main },
            [0.0, fade],
        );
        pen.arc(
            c,
            vec2(wide, wide * 0.24),
            [start + 0.6, start + TAU * 0.6],
            1.6,
            WHITE,
            [0.0, fade],
        );
    }
}
