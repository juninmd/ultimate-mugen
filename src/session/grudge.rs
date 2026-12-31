use super::{Pilot, Session};
use ume_engine::matchs::GrudgeRule;

const TOP_LEVEL: i32 = 8;

impl Session {
    pub(super) fn carry_grudge(&mut self, rule: Option<GrudgeRule>) {
        let rival = self
            .m
            .root_indices()
            .into_iter()
            .find(|&i| self.m.fighters[i].side == 1);
        if let (Some(rule), Some(i)) = (rule, rival) {
            self.m.bear_grudge(i, rule);
        }
    }

    pub(crate) fn sharpen(&mut self, slot: usize, levels: i32) {
        if let Some(Pilot::Cpu(ai)) = self.pilots.get_mut(slot) {
            ai.level = (ai.level + levels).clamp(1, TOP_LEVEL.max(ai.level));
        }
    }
}
