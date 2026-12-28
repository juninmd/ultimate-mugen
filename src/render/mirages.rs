use super::{Gfx, MatchRenderer};
use crate::mirage;
use ume_engine::matchs::Match;

impl MatchRenderer {
    pub(super) fn draw_with_images(&self, g: &mut Gfx, m: &Match, slot: usize, shx: f32, shy: f32) {
        let f = &m.fighters[slot];
        for gap in mirage::gaps(m, f) {
            self.draw_fighter(g, m, f, slot, shx + gap, shy);
        }
        self.draw_fighter(g, m, f, slot, shx, shy);
    }
}
