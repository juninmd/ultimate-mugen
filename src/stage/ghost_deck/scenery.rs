use super::art::{get, Piece};
use super::FLAME;
use crate::boss_arena::glow::{additive, faded, still, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{Backdrop, View};
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

const ARMS: Backdrop = Backdrop {
    height: 196.0,
    zoom_share: 0.32,
    drift: 0.22,
    lift: 0.50,
    sink: -10.0,
};
const RIGGING: Backdrop = Backdrop {
    height: 176.0,
    zoom_share: 0.72,
    drift: 0.62,
    lift: 1.0,
    sink: -10.0,
};
const EYES: [(f32, f32); 2] = [(0.4377, 0.498), (0.5623, 0.498)];

pub(super) fn arms(view: &View, m: &Match) {
    let sway = if still() {
        0.0
    } else {
        7.0 * (wave(m, 0.018, 0.0) - 0.5)
    };
    let swaying = Backdrop {
        sink: ARMS.sink + sway,
        ..ARMS
    };
    swaying.draw(view, get(Piece::Arms));
}

pub(super) fn rigging(view: &View) {
    RIGGING.draw(view, get(Piece::Rigging));
}

pub(super) fn gaze(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let pulse = wave(m, 0.05, 0.0);
    let wrath = m.ordeal.as_ref().is_some_and(|ordeal| ordeal.rages());
    let heat = if wrath { 0.34 } else { 0.14 };
    additive(|| {
        for (u, v) in EYES {
            glow(
                view.left + (u - window.x) / window.w * view.width,
                view.top + (v - window.y) / window.h * view.height,
                view.height * (0.07 + 0.02 * pulse),
                faded(FLAME, heat + 0.16 * pulse),
            );
        }
    });
}
