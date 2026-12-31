use super::{INDIGO, PEARL, SAKURA};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use std::f32::consts::{PI, TAU};
use ume_engine::matchs::{Eye, Match, EYE_HALF};

const FLAKES: u32 = 190;
const WALL: u32 = 26;
const RIM: u32 = 36;
const SOFT: f32 = 46.0;
const MURK: Color = Color::new(0.16, 0.03, 0.17, 1.0);
const PULLED: f32 = 1.9;

fn eye(m: &Match) -> Option<(Eye, bool)> {
    let ordeal = m.ordeal.as_ref()?;
    Some((ordeal.bloom.eye?, ordeal.crack > 0))
}

fn clock(m: &Match) -> f32 {
    if still() {
        0.0
    } else {
        m.game_time as f32
    }
}

pub(super) fn shelter(view: &View, m: &Match) {
    let Some((eye, calm)) = eye(m) else {
        return;
    };
    let s = view.scale;
    let (x, foot) = (view.x(eye.x), view.y(4.0));
    let half = EYE_HALF * s;
    additive(|| {
        glow(x, foot, half * 1.2, faded(PEARL, 0.10));
        let shaft = [
            vec2(x - half * 0.8, view.top),
            vec2(x + half * 0.8, view.top),
            vec2(x + half, foot),
            vec2(x - half, foot),
        ];
        poly::grad_v(&shaft, faded(PEARL, 0.01), faded(PEARL, 0.045));
    });
    let ink = faded(if calm { INDIGO } else { PEARL }, 0.75);
    let rim = |k: u32| {
        let turn = k as f32 / RIM as f32 * TAU;
        vec2(x + turn.cos() * half, foot + turn.sin() * 10.0 * s)
    };
    for k in 0..RIM {
        let (a, b) = (rim(k), rim(k + 1));
        draw_line(a.x, a.y, b.x, b.y, 2.0 * s, ink);
    }
}

pub(super) fn rages(view: &View, m: &Match) {
    let Some((eye, calm)) = eye(m) else {
        return;
    };
    let force = if calm { 0.30 } else { 1.0 };
    let half = EYE_HALF * view.scale;
    let x = view.x(eye.x);
    murk(view, x, half, force);
    flakes(view, m, x, half, force);
    for side in [-1.0, 1.0] {
        wall(view, m, x + side * half, side, force, eye.pulled > 0);
    }
}

fn murk(view: &View, x: f32, half: f32, force: f32) {
    let (top, foot) = (view.top, view.top + view.height);
    let soft = SOFT * view.scale;
    let thick = faded(MURK, 0.52 * force);
    let none = faded(MURK, 0.0);
    let (left, right) = (view.left, view.left + view.width);
    let slab = |from: f32, to: f32, near: Color, far: Color| {
        let (a, b) = (from.clamp(left, right), to.clamp(left, right));
        if b - a > 0.5 {
            let quad = [vec2(a, top), vec2(b, top), vec2(b, foot), vec2(a, foot)];
            poly::grad_h(&quad, near, far);
        }
    };
    slab(left, x - half - soft, thick, thick);
    slab(x - half - soft, x - half, thick, none);
    slab(x + half, x + half + soft, none, thick);
    slab(x + half + soft, right, thick, thick);
}

fn flake(at: Vec2, long: f32, turn: f32, ink: Color) {
    let way = vec2(turn.cos(), turn.sin()) * long;
    let side = vec2(-way.y, way.x) * 0.36;
    draw_triangle(at - way, at + side, at + way, ink);
    draw_triangle(at - way, at + way, at - side, ink);
}

fn flakes(view: &View, m: &Match, x: f32, half: f32, force: f32) {
    let (time, s) = (clock(m), view.scale);
    let wide = view.width + 60.0 * s;
    for k in 0..FLAKES {
        let own = scatter(k, 141);
        let speed = (3.2 + 5.6 * own) * s;
        let run = scatter(k, 142) * wide + time * speed + view.camera_x * -s * (0.7 + 0.5 * own);
        let at = vec2(
            view.left - 30.0 * s + run.rem_euclid(wide),
            view.top
                + scatter(k, 143) * view.height * 0.92
                + (time * 0.05 + k as f32).sin() * 12.0 * s,
        );
        let deep = ((at.x - x).abs() - half) / (26.0 * s);
        if deep <= 0.0 {
            continue;
        }
        let ink = if k % 4 == 0 { PEARL } else { SAKURA };
        let long = (3.0 + 5.4 * own) * s;
        let turn = time * (0.06 + 0.08 * own) + k as f32;
        flake(at, long, turn, faded(ink, 0.9 * force * deep.min(1.0)));
    }
}

fn wall(view: &View, m: &Match, x: f32, side: f32, force: f32, pulled: bool) {
    let (time, s) = (clock(m), view.scale);
    let tall = view.y(4.0) - view.top;
    let haste = if pulled { PULLED } else { 1.0 };
    for k in 0..WALL {
        let own = scatter(k, 151 + (side > 0.0) as u32);
        let climb = (own + time * 0.006 * haste * (0.7 + 0.6 * scatter(k, 153))).fract();
        let swing = (time * 0.09 * haste + k as f32 * 1.7).sin();
        let at = vec2(
            x + side * (6.0 + 9.0 * swing) * s,
            view.y(4.0) - climb * tall,
        );
        let ink = if swing > 0.3 { PEARL } else { SAKURA };
        let fade = (climb * PI).sin();
        flake(
            at,
            (4.0 + 3.0 * own) * s,
            1.2 + swing,
            faded(ink, 0.95 * force * fade),
        );
    }
    let edge = [
        vec2(x - 5.0 * s, view.top),
        vec2(x + 5.0 * s, view.top),
        vec2(x + 5.0 * s, view.y(4.0)),
        vec2(x - 5.0 * s, view.y(4.0)),
    ];
    additive(|| poly::grad_v(&edge, faded(SAKURA, 0.03), faded(SAKURA, 0.20 * force)));
}
