use super::*;
use crate::matchs::Pillar;

const TOUCH: f32 = 38.0;
const STEP_BACK: f32 = 90.0;

impl Ai {
    pub(super) fn breaks_the_pillars(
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
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        let gap = e.pos.x - f.pos.x;
        if e.move_type == 'A' && gap.abs() < STEP_BACK && self.r() < GUARD_SHARE {
            return Some(if gap > 0.0 { k::L } else { k::R });
        }
        let far = |pillar: &Pillar| (pillar.x - f.pos.x).abs();
        let pillar = ordeal
            .shrine
            .pillars()
            .iter()
            .filter(|pillar| pillar.stands())
            .min_by(|a, b| far(a).total_cmp(&far(b)))?;
        if far(pillar) > TOUCH {
            return Some(if pillar.x > f.pos.x { k::R } else { k::L });
        }
        if self.cooldown > 0 || pillar.shaken > 0 || waves_near(m, f) {
            return Some(0);
        }
        self.cooldown = BLOW_REST;
        Some(k::Y)
    }
}
