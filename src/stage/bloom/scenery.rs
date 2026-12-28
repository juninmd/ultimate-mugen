use super::{INDIGO, SAKURA};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{Backdrop, View};
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

pub(super) const GROVE: Backdrop = Backdrop {
    height: 210.0,
    zoom_share: 0.70,
    drift: 0.58,
    lift: 1.0,
    sink: 14.0,
};
const HEART: (f32, f32) = (0.5, 0.40);

pub(super) fn heart(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let x = view.left + (HEART.0 - window.x) / window.w * view.width;
    let y = view.top + (HEART.1 - window.y) / window.h * view.height;
    let beat = wave(m, 0.021, 0.0);
    additive(|| {
        glow(
            x,
            y,
            view.height * (0.44 + 0.05 * beat),
            faded(SAKURA, 0.02 + 0.04 * beat),
        );
        glow(x, y, view.height * 0.70, faded(INDIGO, 0.02));
    });
}
