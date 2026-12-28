use super::{FROST, ICE};
use crate::boss_arena::glow::{additive, faded, still, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, MANTLE};

const CHEST: f32 = 54.0;
const ORBIT: (f32, f32) = (52.0, 15.0);
const SHARD: (f32, f32) = (8.5, 25.0);
const DEEP: Color = Color::new(0.10, 0.36, 0.62, 1.0);

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m
        .ordeal
        .as_ref()
        .filter(|ordeal| ordeal.crack == 0 && ordeal.globe.is_none())
    else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id && f.alive) else {
        return;
    };
    let s = view.scale;
    let heart = vec2(view.x(villain.pos.x), view.y(villain.pos.y - CHEST));
    let strength = ordeal.hearth.mantle as f32 / MANTLE as f32;
    additive(|| {
        glow(
            heart.x,
            heart.y,
            (66.0 + 6.0 * wave(m, 0.05, 0.0)) * s,
            faded(ICE, 0.05 + 0.07 * strength),
        )
    });
    let turn = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.024
    };
    for k in 0..ordeal.hearth.mantle {
        let angle = k as f32 / MANTLE as f32 * std::f32::consts::TAU + turn;
        let near = angle.sin();
        let lift = wave(m, 0.06, k as f32 * 1.7) * 7.0;
        let at = heart
            + vec2(
                angle.cos() * ORBIT.0,
                near * ORBIT.1 - lift - 6.0 * (k % 2) as f32,
            ) * s;
        shard(at, 0.82 + 0.22 * near, s, 0.72 + 0.28 * near);
    }
}

pub(super) fn shard(at: Vec2, size: f32, s: f32, alpha: f32) {
    let (half, tall) = (SHARD.0 * size * s, SHARD.1 * size * s);
    let (top, foot) = (at - vec2(0.0, tall), at + vec2(0.0, tall));
    let (left, right) = (
        at + vec2(-half, -tall * 0.24),
        at + vec2(half, -tall * 0.24),
    );
    let waist = at + vec2(-half * 0.16, tall * 0.06);
    poly::grad_v(&[top, waist, left], faded(FROST, alpha), faded(ICE, alpha));
    poly::grad_v(
        &[top, right, waist],
        faded(ICE, alpha * 0.9),
        faded(DEEP, alpha),
    );
    poly::grad_v(
        &[left, waist, foot],
        faded(ICE, alpha * 0.9),
        faded(DEEP, alpha),
    );
    poly::grad_v(&[waist, right, foot], faded(DEEP, alpha), faded(ICE, alpha));
    for (a, b) in [(top, left), (left, foot), (foot, right), (right, top)] {
        draw_line(a.x, a.y, b.x, b.y, 0.8 * s, faded(FROST, 0.75 * alpha));
    }
}
