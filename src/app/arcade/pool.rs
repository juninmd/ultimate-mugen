//! Fighter pools: the select screen lists every registry char, opponent draws keep the gated pool.
use crate::app::App;

impl App {
    pub(crate) fn playable(&self) -> Vec<usize> {
        (0..self.reg.chars.len()).collect()
    }

    pub(crate) fn opponent_pool(&self) -> Vec<usize> {
        let allows = self.route_gate();
        (0..self.reg.chars.len())
            .filter(|&i| {
                if !allows(i) {
                    false
                } else if !self.reg.chars[i].boss {
                    true
                } else {
                    let id = self.reg.chars[i]
                        .id
                        .strip_prefix("umf:")
                        .unwrap_or(&self.reg.chars[i].id);
                    self.boss_progression.is_unlocked(id)
                }
            })
            .collect()
    }
}
