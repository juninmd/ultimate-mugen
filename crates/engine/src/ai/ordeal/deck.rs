use super::*;

const TOUCH: f32 = 36.0;
const STEP_BACK: f32 = 90.0;

impl Ai {
    pub(super) fn mans_the_guns(&mut self, m: &Match, me: usize, ordeal: &Ordeal) -> Option<u32> {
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
        let away = if gap > 0.0 { k::L } else { k::R };
        let guard = if e.move_type == 'A' && gap.abs() < STEP_BACK {
            away
        } else {
            0
        };
        let burning = ordeal.battery.guns().iter().any(|gun| gun.fuse > 0);
        if burning || ordeal.battery.shots().next().is_some() {
            return Some(guard);
        }
        let far = |gun: &Gun| (gun.x - f.pos.x).abs();
        let Some(gun) = ordeal
            .battery
            .guns()
            .iter()
            .filter(|gun| gun.ready())
            .min_by(|a, b| far(a).total_cmp(&far(b)))
        else {
            return Some(guard);
        };
        if far(gun) > TOUCH {
            return Some(if gun.x > f.pos.x { k::R } else { k::L });
        }
        if self.cooldown > 0 || waves_near(m, f) {
            return Some(guard);
        }
        self.cooldown = BLOW_REST;
        Some(k::Y)
    }
}
