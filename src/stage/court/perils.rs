use super::BLOOD;
use crate::boss_arena::view::View;
use crate::gfx::Color;
use crate::skyfall::perils::{laser, sights};
use ume_engine::matchs::{Match, PerilKind};

pub(crate) fn tone(_: PerilKind) -> Color {
    BLOOD
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        sights(view, m, peril);
    }
}

pub(super) fn loose(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| peril.loose()) {
        laser(view, peril);
    }
}
