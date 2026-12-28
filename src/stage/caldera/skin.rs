use super::{EMBER, LAVA};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::storm_eye::strokes::arc;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, CRACK_TICKS};

const CHEST: f32 = 52.0;
const FISSURES: [(f32, f32); 6] = [
    (-26.0, -84.0),
    (20.0, -96.0),
    (32.0, -46.0),
    (-32.0, -38.0),
    (14.0, -10.0),
    (-14.0, -8.0),
];

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref().filter(|ordeal| ordeal.crack > 0) else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id && f.alive) else {
        return;
    };
    let left = ordeal.crack as f32 / CRACK_TICKS as f32;
    let (x, y, s) = (
        view.x(villain.pos.x),
        view.y(villain.pos.y - CHEST),
        view.scale,
    );
    let beat = wave(m, 0.30, 0.0);
    additive(|| {
        glow(
            x,
            y,
            (58.0 + 14.0 * beat) * s,
            faded(LAVA, 0.30 + 0.35 * left),
        );
        glow(x, y, 22.0 * s, faded(EMBER, 0.55 * left));
        for (k, (dx, dy)) in FISSURES.into_iter().enumerate() {
            let tip = vec2(x + dx * s, view.y(villain.pos.y + dy));
            arc(
                vec2(x, y),
                tip,
                k as u32 * 53 + 7,
                0.34,
                1.2 * s,
                faded(EMBER, (0.45 + 0.4 * beat) * left.sqrt()),
            );
        }
    });
}
