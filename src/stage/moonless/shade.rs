use super::{BLOOD, NIGHT, VIOLET};
use crate::boss_arena::glow::{additive, faded, scatter, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

const WISPS: u32 = 15;
const TALL: f32 = 112.0;
const HALF: f32 = 27.0;
const EYES: f32 = 92.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref().filter(|ordeal| ordeal.crack == 0) else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id && f.alive) else {
        return;
    };
    let s = view.scale;
    let (x, foot) = (view.x(villain.pos.x), view.y(villain.pos.y + 3.0));
    if ordeal.moon.bared {
        let beat = wave(m, 0.24, 0.0);
        additive(|| {
            glow(
                x,
                foot - 52.0 * s,
                (66.0 + 8.0 * beat) * s,
                faded(BLOOD, 0.26),
            )
        });
        return;
    }
    for k in 0..WISPS {
        let across = (k as f32 + 0.5) / WISPS as f32 * 2.0 - 1.0;
        let own = scatter(k, 81);
        let lick = wave(m, 0.07 + 0.06 * own, k as f32 * 1.9);
        let start = (0.55 * own) * TALL;
        let high = start + TALL * (0.34 + 0.30 * lick) * (1.0 - 0.35 * across.abs());
        let base = x + across * HALF * s;
        let wide = (7.0 + 5.0 * own) * s;
        let bend = ((lick - 0.5) * 20.0 - across * 8.0) * s;
        let ink = if k % 4 == 0 { VIOLET } else { NIGHT };
        draw_triangle(
            vec2(base - wide, foot - start * s),
            vec2(base + wide, foot - start * s),
            vec2(base + bend, foot - high * s),
            faded(ink, if k % 4 == 0 { 0.30 } else { 0.66 }),
        );
    }
    draw_ellipse_segments(x, foot, 44.0 * s, 7.0 * s, 0.0, 26, faded(NIGHT, 0.85));
    additive(|| {
        let at = x + villain.facing * 5.0 * s;
        let y = foot - EYES * s;
        glow(
            at,
            y,
            13.0 * s,
            faded(BLOOD, 0.65 + 0.3 * wave(m, 0.09, 0.0)),
        );
    });
}
