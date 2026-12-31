use super::*;
use crate::matchs::{Bell, PARRY_TICKS};

const TOUCH: f32 = 40.0;
const FEAR: f32 = 80.0;
const HASTE: f32 = 26.0;

impl Ai {
    pub(super) fn answers_the_bell(
        &mut self,
        m: &Match,
        me: usize,
        ordeal: &Ordeal,
    ) -> Option<u32> {
        let f = &m.fighters[me];
        let e = &m.fighters[m.idx(ordeal.id)?];
        if f.faction == e.faction {
            return None;
        }
        let gap = e.pos.x - f.pos.x;
        let back = if f.facing > 0.0 { k::L } else { k::R };
        if let Some(duel) = ordeal.toll.duel.as_ref() {
            self.queue.clear();
            if duel.left == duel.ticks - 1 {
                self.hold_ticks = 3 + (self.r() * HASTE) as i32;
            }
            return Some(if duel.left <= self.hold_ticks.max(2) {
                back
            } else {
                0
            });
        }
        if let Some(step) = dodge(ordeal, f, |_| true) {
            self.queue.clear();
            return Some(step);
        }
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        self.queue.clear();
        self.hold_ticks = 0;
        self.cooldown = (self.cooldown - 1).max(0);
        let guard = if e.move_type == 'A' && gap.abs() < FEAR {
            back
        } else {
            0
        };
        let far = |bell: &Bell| (bell.x - f.pos.x).abs();
        let Some(bell) = ordeal
            .toll
            .bells()
            .iter()
            .filter(|bell| bell.rest < PARRY_TICKS * 4)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
        else {
            return Some(guard);
        };
        if far(bell) > TOUCH {
            return Some(if bell.x > f.pos.x { k::R } else { k::L });
        }
        if self.cooldown > 0 || bell.rest > 0 {
            return Some(guard);
        }
        self.cooldown = BLOW_REST;
        Some(k::Y)
    }
}
