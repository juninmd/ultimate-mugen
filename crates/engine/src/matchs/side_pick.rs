use super::Match;
use crate::input::k;

pub const SIDE_PICK_TICKS: i32 = 9;
const AIM_REACH: f32 = 640.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Aim {
    pub foe: Option<u32>,
    leaning: i32,
}

impl Aim {
    fn lean(&mut self, bits: u32) -> Option<f32> {
        let way = match (bits & k::L != 0, bits & k::R != 0) {
            _ if bits & k::D != 0 => 0,
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        };
        self.leaning = if way == 0 {
            0
        } else if self.leaning.signum() == way {
            self.leaning + way
        } else {
            way
        };
        (self.leaning.abs() >= SIDE_PICK_TICKS).then_some(way as f32)
    }
}

impl Match {
    fn can_be_picked(&self, i: usize, foe: usize) -> bool {
        let f = &self.fighters[foe];
        !f.is_helper
            && !f.destroyed
            && f.alive
            && f.life > 0.0
            && f.faction != self.fighters[i].faction
            && f.state_no != super::ENGINE_STATE_ARENA_EXIT
    }

    fn nearest_on_side(&self, i: usize, way: f32) -> Option<u32> {
        let x = self.fighters[i].pos.x;
        (0..self.fighters.len())
            .filter(|&foe| self.can_be_picked(i, foe))
            .map(|foe| ((self.fighters[foe].pos.x - x) * way, self.fighters[foe].id))
            .filter(|&(gap, _)| gap >= 0.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    pub(super) fn side_pick_step(&mut self) {
        if self.swarm.is_none() {
            return;
        }
        for i in 0..self.fighters.len() {
            if self.fighters[i].is_helper {
                continue;
            }
            if !self.fighters[i].piloted {
                self.fighters[i].aim = Aim::default();
                continue;
            }
            let bits = self.fighters[i].history.at(self.fighters[i].history.tick);
            let way = self.fighters[i].aim.lean(bits);
            let foe = way
                .and_then(|way| self.nearest_on_side(i, way))
                .or_else(|| self.held_aim(i));
            self.fighters[i].aim.foe = foe;
        }
    }

    fn held_aim(&self, i: usize) -> Option<u32> {
        let foe = self.idx(self.fighters[i].aim.foe?)?;
        let gap = self.fighters[foe].pos.x - self.fighters[i].pos.x;
        if !self.can_be_picked(i, foe) || gap.abs() > AIM_REACH {
            return None;
        }
        self.nearest_on_side(i, if gap < 0.0 { -1.0 } else { 1.0 })
    }
}
