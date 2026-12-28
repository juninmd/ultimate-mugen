use super::{Pilot, Session};
use crate::controls::Controls;
use ume_engine::fighter::Fighter;

impl Session {
    pub fn commanded(&self) -> &Fighter {
        let roots = self.m.root_indices();
        let slot = self
            .pilots
            .iter()
            .position(|p| matches!(p, Pilot::Human(0)));
        let index = slot
            .and_then(|slot| self.pilot_fighter(slot, &roots))
            .unwrap_or(0);
        &self.m.fighters[index]
    }
}

pub(super) fn follow(c: &mut Controls, player: usize, fighter: u32) {
    let player = player.min(1);
    let before = c.shortcuts.driven[player].replace(fighter);
    if before.is_some_and(|id| id != fighter) {
        c.touch.macro_q[player].clear();
    }
}
