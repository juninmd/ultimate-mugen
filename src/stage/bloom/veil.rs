use super::{PEARL, SAKURA};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::mirage::petal::petal;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, VEIL};

const PETALS: u32 = 34;
const CHEST: f32 = 54.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref().filter(|ordeal| ordeal.crack == 0) else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id && f.alive) else {
        return;
    };
    let s = view.scale;
    let whole = ordeal.bloom.veil as f32 / VEIL as f32;
    let caught = ordeal.bloom.calm_at(villain.pos.x);
    let (x, y) = (view.x(villain.pos.x), view.y(villain.pos.y - CHEST));
    additive(|| {
        let ink = if caught { PEARL } else { SAKURA };
        glow(x, y, 74.0 * s, faded(ink, 0.04 + 0.08 * whole));
    });
    let time = if still() { 0.0 } else { m.game_time as f32 };
    let kept = (PETALS as f32 * whole).ceil() as u32;
    for k in 0..kept {
        let own = scatter(k, 161);
        let turn = time * (0.045 + 0.03 * own) + k as f32 * 2.399;
        let deep = turn.sin();
        if deep < -0.35 {
            continue;
        }
        let reach = (32.0 + 14.0 * own) * if caught { 1.25 } else { 1.0 };
        let high = (scatter(k, 162) * 2.0 - 1.0) * 52.0 + (time * 0.05 + k as f32).sin() * 4.0;
        let at = vec2(x + turn.cos() * reach * s, y + (high + deep * 5.0) * s);
        let lean = turn + own * 3.0;
        petal(
            at,
            vec2(lean.cos(), lean.sin()),
            (14.0 + 7.0 * own) * s,
            4.6 * s,
            (SAKURA, PEARL),
            0.62 + 0.34 * deep.max(0.0),
        );
    }
}
