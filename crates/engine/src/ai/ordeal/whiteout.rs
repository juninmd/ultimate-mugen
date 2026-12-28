use super::*;
use crate::matchs::{Fire, HEAT_FULL, KINDLED};

const LAP: f32 = 46.0;
const SATED: i32 = HEAT_FULL - 60;
const CHILLED: i32 = KINDLED + 50;

impl Ai {
    pub(super) fn carries_the_fire(
        &mut self,
        m: &Match,
        me: usize,
        ordeal: &Ordeal,
    ) -> Option<u32> {
        let f = &m.fighters[me];
        let heat = ordeal.hearth.heat(me)?;
        if let Some(step) = dodge(ordeal, f, |_| true) {
            self.queue.clear();
            return Some(step);
        }
        let far = |fire: &Fire| (fire.x - f.pos.x).abs();
        let warming = |fire: &Fire| fire.burns() && far(fire) < LAP * 1.6 && heat < SATED;
        let fires = ordeal.hearth.fires();
        if heat > CHILLED && !fires.iter().any(warming) {
            return self.brawls(m, me, ordeal.id);
        }
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        let fire = fires.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
        if far(fire) > LAP {
            return Some(if fire.x > f.pos.x { k::R } else { k::L });
        }
        if fire.burns() || self.cooldown > 0 {
            return Some(0);
        }
        self.cooldown = BLOW_REST;
        Some(k::Y)
    }
}
