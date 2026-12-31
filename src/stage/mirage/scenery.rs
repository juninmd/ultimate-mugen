use super::petal::petal;
use super::{AQUA, BLUSH, LAMP, ROSE};
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{Backdrop, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

pub(super) const GARDEN: Backdrop = Backdrop {
    height: 206.0,
    zoom_share: 0.70,
    drift: 0.58,
    lift: 1.0,
    sink: 14.0,
};
const SUN: (f32, f32) = (0.5, 0.40);
const RINGS: u32 = 9;
const LAP: f32 = 230.0;
const PETALS: u32 = 20;

fn clock(m: &Match) -> f32 {
    if still() {
        0.0
    } else {
        m.game_time as f32
    }
}

pub(super) fn dawn(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let x = view.left + (SUN.0 - window.x) / window.w * view.width;
    let y = view.top + (SUN.1 - window.y) / window.h * view.height;
    additive(|| {
        let beat = wave(m, 0.017, 0.0);
        glow(
            x,
            y,
            view.height * (0.44 + 0.04 * beat),
            faded(LAMP, 0.05 + 0.05 * beat),
        );
    });
}

pub(super) fn ripples(view: &View, m: &Match) {
    let s = view.scale;
    let time = clock(m) * 0.006;
    let first = (view.camera_x / LAP).floor() - (RINGS / 2) as f32;
    for k in 0..RINGS {
        let slot = first + k as f32;
        let own = slot.abs() as u32 * 2 + u32::from(slot < 0.0);
        let life = (scatter(own, 71) + time * (0.7 + 0.5 * scatter(own, 72))).fract();
        let x = view.x((slot + scatter(own, 73)) * LAP);
        let r = (6.0 + 46.0 * life) * s;
        if view.shows(x - r, x + r) {
            ring(
                vec2(x, view.y(6.0 + 6.0 * scatter(own, 74))),
                r,
                s,
                0.5 * (1.0 - life),
            );
        }
    }
    for f in m.roots().filter(|f| f.alive && f.pos.y > -3.0) {
        let life = (clock(m) * 0.022 + scatter(f.id, 75)).fract();
        let at = vec2(view.x(f.pos.x), view.y(4.0));
        ring(at, (14.0 + 34.0 * life) * s, s, 0.65 * (1.0 - life));
    }
}

fn ring(at: Vec2, r: f32, s: f32, alpha: f32) {
    const SIDES: u32 = 22;
    let point = |k: u32| {
        let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
        at + vec2(a.cos() * r, a.sin() * r * 0.17)
    };
    for k in 0..SIDES {
        let (a, b) = (point(k), point(k + 1));
        draw_line(a.x, a.y, b.x, b.y, 1.0 * s, faded(AQUA, alpha));
    }
}

pub(super) fn blossoms(view: &View, m: &Match) {
    let time = clock(m);
    for k in 0..PETALS {
        let own = 0.6 + 0.8 * scatter(k, 81);
        let fall = (scatter(k, 82) + time * 0.0021 * own).fract();
        let drift = scatter(k, 83) * view.width - time * 0.9 * own - view.camera_x * view.scale;
        let x = view.left + drift.rem_euclid(view.width);
        let y = view.top + fall * view.height;
        let spin = time * 0.03 * own + k as f32;
        let way = vec2(spin.cos(), spin.sin() * 0.7);
        petal(
            vec2(x, y),
            way,
            7.5 * own * view.scale,
            2.6 * own * view.scale,
            (ROSE, BLUSH),
            0.85,
        );
    }
}
