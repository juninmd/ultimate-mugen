use super::{EMBER, GOLD};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{Backdrop, View};
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

pub(super) const FIELD: Backdrop = Backdrop {
    height: 210.0,
    zoom_share: 0.70,
    drift: 0.58,
    lift: 1.0,
    sink: 14.0,
};
const SUN: (f32, f32) = (0.5, 0.62);

pub(super) fn low_sun(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let x = view.left + (SUN.0 - window.x) / window.w * view.width;
    let y = view.top + (SUN.1 - window.y) / window.h * view.height;
    let beat = wave(m, 0.017, 0.0);
    additive(|| {
        glow(
            x,
            y,
            view.height * (0.50 + 0.04 * beat),
            faded(GOLD, 0.09 + 0.05 * beat),
        );
        glow(x, y, view.height * 0.22, faded(EMBER, 0.08));
    });
}
