use super::{BLOOD, VIOLET};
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
const DISC: (f32, f32) = (0.5, 0.30);

pub(super) fn corona(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let x = view.left + (DISC.0 - window.x) / window.w * view.width;
    let y = view.top + (DISC.1 - window.y) / window.h * view.height;
    let beat = wave(m, 0.019, 0.0);
    additive(|| {
        glow(
            x,
            y,
            view.height * (0.46 + 0.05 * beat),
            faded(VIOLET, 0.06 + 0.08 * beat),
        );
        glow(
            x,
            view.ground - view.height * 0.16,
            view.height * 0.40,
            faded(BLOOD, 0.05),
        );
    });
}
