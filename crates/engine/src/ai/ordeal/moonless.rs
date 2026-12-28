use super::*;
use crate::matchs::Mirror;

const TOUCH: f32 = 40.0;
const STEP_BACK: f32 = 90.0;

impl Ai {
    pub(super) fn turns_the_mirrors(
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
        let gap = e.pos.x - f.pos.x;
        if ordeal.moon.bared && gap.abs() < STEP_BACK * 2.0 {
            return self.brawls(m, me, ordeal.id);
        }
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        let away = if gap > 0.0 { k::L } else { k::R };
        let guard = if e.move_type == 'A' && gap.abs() < STEP_BACK {
            away
        } else {
            0
        };
        let far = |mirror: &Mirror| (mirror.x - f.pos.x).abs();
        let Some(mirror) = ordeal
            .moon
            .mirrors()
            .iter()
            .filter(|mirror| mirror.dull == 0 && ordeal.moon.glint.is_none())
            .min_by(|a, b| far(a).total_cmp(&far(b)))
        else {
            return Some(guard);
        };
        if far(mirror) > TOUCH {
            return Some(if mirror.x > f.pos.x { k::R } else { k::L });
        }
        if self.cooldown > 0 || !ordeal.moon.lights(mirror.x) {
            return Some(guard);
        }
        self.cooldown = BLOW_REST;
        Some(k::Y)
    }
}
