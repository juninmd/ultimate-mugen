use super::*;
use crate::matchs::{Tree, EYE_HALF};

const TOUCH: f32 = 40.0;
const FEAR: f32 = 80.0;
const HAVEN: f32 = 0.6;

impl Ai {
    pub(super) fn follows_the_eye(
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
        let eye = ordeal.bloom.eye?;
        let caught = (e.pos.x - eye.x).abs() <= EYE_HALF;
        if caught {
            return self.brawls(m, me, ordeal.id);
        }
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        let walk = |x: f32| Some(if x > f.pos.x { k::R } else { k::L });
        let near = |tree: &Tree| (tree.x - e.pos.x).abs();
        let tree = ordeal
            .bloom
            .trees()
            .iter()
            .filter(|tree| tree.rest == 0)
            .min_by(|a, b| near(a).total_cmp(&near(b)));
        if let Some(tree) = tree.filter(|tree| near(tree) < EYE_HALF * 2.0 && eye.pulled == 0) {
            if (tree.x - f.pos.x).abs() > TOUCH {
                return walk(tree.x);
            }
            if self.cooldown == 0 {
                self.cooldown = BLOW_REST;
                return Some(k::Y);
            }
            return Some(0);
        }
        if (eye.x - f.pos.x).abs() > EYE_HALF * HAVEN {
            return walk(eye.x);
        }
        let gap = e.pos.x - f.pos.x;
        let away = if gap > 0.0 { k::L } else { k::R };
        Some(if e.move_type == 'A' && gap.abs() < FEAR {
            away
        } else {
            0
        })
    }
}
