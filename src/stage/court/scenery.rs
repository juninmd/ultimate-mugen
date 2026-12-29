use super::{BLOOD, FLAME};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{Backdrop, View};
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

pub(super) const ARCADE: Backdrop = Backdrop {
    height: 214.0,
    zoom_share: 0.70,
    drift: 0.58,
    lift: 1.0,
    sink: 16.0,
};
const ASPECT: f32 = 1024.0 / 453.0;
const TORCHES: [(f32, f32); 4] = [
    (0.1708, 0.52),
    (0.2458, 0.52),
    (0.7542, 0.52),
    (0.8292, 0.52),
];
const EMBLEM: (f32, f32) = (0.5, 0.21);

pub(super) fn on_screen(view: &View, m: &Match, (u, v): (f32, f32)) -> (f32, f32) {
    let window = sky_window(view, m.arena_half);
    (
        view.left + (u - window.x) / window.w * view.width,
        view.top + (v - window.y) / window.h * view.height,
    )
}

pub(super) fn star(view: &View, m: &Match) {
    let (x, y) = on_screen(view, m, EMBLEM);
    let beat = wave(m, 0.05, 0.0);
    let wrath = m.ordeal.as_ref().is_some_and(|ordeal| ordeal.rages());
    let heat = if wrath { 0.55 } else { 0.16 };
    additive(|| {
        glow(
            x,
            y,
            view.height * (0.13 + 0.03 * beat),
            faded(BLOOD, heat + 0.12 * beat),
        )
    });
}

pub(super) fn torches(view: &View, m: &Match) {
    additive(|| {
        ARCADE.each_tile(view, ASPECT, |x, y, w, h| {
            for (k, (u, v)) in TORCHES.into_iter().enumerate() {
                let flicker = 0.6 * wave(m, 0.19, k as f32 * 2.3) + 0.4 * wave(m, 0.43, k as f32);
                let ink = faded(FLAME, 0.22 + 0.14 * flicker);
                glow(x + u * w, y + v * h, h * (0.13 + 0.02 * flicker), ink);
            }
        });
    });
}
