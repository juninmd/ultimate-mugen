use super::*;

pub const FURY_GAIN: f32 = 1.25;
const FURY_ROUND: i32 = 2;

impl Fighter {
    pub(crate) fn fury_gain(&self) -> f32 {
        if self.fury {
            FURY_GAIN
        } else {
            1.0
        }
    }
}

impl Match {
    pub(super) fn wake_final_boss_fury(&mut self) {
        let furious = self.final_boss && self.round_no >= FURY_ROUND;
        for f in self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.side == 1 && !f.possessed)
        {
            f.fury = furious;
            if furious {
                f.power = f.power_max;
            }
        }
    }

    pub(super) fn announce_fury(&mut self) {
        if let Some(fighter) = self
            .fighters
            .iter()
            .find(|f| f.fury && !f.is_helper)
            .map(|f| f.id)
        {
            self.events.push(Event::BossPhase { fighter, phase: 1 });
        }
    }
}
