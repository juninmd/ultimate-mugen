use super::LANE_REACH;
use crate::matchs::{Match, Projectile};
use crate::ring3d::Drift;

const LEASH: f32 = 26.0;

impl Match {
    pub fn depth_of(&self, drift: &Drift) -> f32 {
        if self.lanes.active && drift.loose { drift.side } else { 0.0 }
    }

    pub fn shot_lane(&self, p: &Projectile) -> f32 {
        if p.drift.loose {
            return p.drift.side;
        }
        self.idx(p.owner).or_else(|| self.idx(p.root)).map_or(0.0, |i| self.lane_of(i))
    }

    pub(crate) fn lane_shot_misses(&self, p: &Projectile, target: usize) -> bool {
        self.lanes.active && (self.shot_lane(p) - self.lane_of(target)).abs() > LANE_REACH
    }

    pub(crate) fn settle_lanes(&mut self) {
        if !self.lanes.active {
            return;
        }
        for i in 0..self.fighters.len() {
            let f = &self.fighters[i];
            if !f.is_helper {
                continue;
            }
            let Some(owner) = self.idx(f.root) else { continue };
            let (x, lane) = (self.fighters[owner].pos.x, self.fighters[owner].lane);
            let f = &mut self.fighters[i];
            if !f.drift.loose || f.bind.is_some() || (f.pos.x - x).abs() < LEASH {
                f.lane = lane;
                f.drift.loose = true;
            }
        }
        for i in 0..self.projectiles.len() {
            if !self.projectiles[i].drift.loose {
                let side = self.shot_lane(&self.projectiles[i]);
                self.projectiles[i].drift = Drift { loose: true, side, ..Drift::default() };
            }
        }
        for i in 0..self.explods.len() {
            let e = &self.explods[i];
            let held = e.bind_to.filter(|_| e.bind_time != 0);
            if e.screen || (e.drift.loose && held.is_none()) {
                continue;
            }
            let side = self.idx(held.unwrap_or(e.owner)).map_or(0.0, |i| self.lane_of(i));
            self.explods[i].drift = Drift { loose: true, side, ..Drift::default() };
        }
    }
}
