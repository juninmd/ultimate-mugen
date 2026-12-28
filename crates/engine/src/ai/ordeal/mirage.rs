use super::*;
use crate::matchs::Lamp;

const TOUCH: f32 = 40.0;
const STEP_BACK: f32 = 90.0;
const ALONE: usize = 1;

impl Ai {
    pub(super) fn seeks_the_true_one(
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
        if let Some(step) = dodge(ordeal, f, |_| true) {
            self.queue.clear();
            return Some(step);
        }
        let far = |lamp: &Lamp| (lamp.x - f.pos.x).abs();
        let lamp = ordeal
            .mirage
            .lamps()
            .iter()
            .filter(|lamp| lamp.rest == 0)
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        let seen = ordeal.mirage.clarity > 0 || ordeal.mirage.gaps().count() <= ALONE;
        let Some(lamp) = lamp.filter(|_| !seen) else {
            return self.brawls(m, me, ordeal.id);
        };
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        if far(lamp) > TOUCH {
            return Some(if lamp.x > f.pos.x { k::R } else { k::L });
        }
        let gap = e.pos.x - f.pos.x;
        if self.cooldown > 0 {
            let pressed = e.move_type == 'A' && gap.abs() < STEP_BACK;
            let away = if gap > 0.0 { k::L } else { k::R };
            return Some(if pressed { away } else { 0 });
        }
        self.cooldown = BLOW_REST;
        Some(k::Y)
    }
}
