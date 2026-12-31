use super::LANE_REACH;
use crate::matchs::{Match, Projectile};
use crate::ring3d::Drift;

const LEASH: f32 = 26.0;

impl Match {
    pub fn depth_of(&self, drift: &Drift) -> f32 {
        if self.lanes.active && drift.loose {
            drift.side
        } else {
            0.0
        }
    }

    pub fn shot_lane(&self, p: &Projectile) -> f32 {
        if p.drift.loose {
            return p.drift.side;
        }
        self.idx(p.owner)
            .or_else(|| self.idx(p.root))
            .map_or(0.0, |i| self.lane_of(i))
    }

    pub(crate) fn lane_shot_misses(&self, p: &Projectile, target: usize) -> bool {
        self.lanes.active && (self.shot_lane(p) - self.lane_of(target)).abs() > LANE_REACH
    }

    pub(crate) fn settle_lanes(&mut self) {
        if !self.lanes.active {
            return;
        }
        for i in 0..self.fighters.len() {
            let f = &mut self.fighters[i];
            if !f.is_helper {
                if f.state_no == 0 && f.free_feet() && f.stride.walking() {
                    if let Some(a) = f.def.anims.get(&20) {
                        let total: i32 = a.frames.iter().map(|fr| fr.time.max(1)).sum();
                        if total > 0 {
                            let mut rem = (f.stride.ticks - 1).rem_euclid(total);
                            let mut elem = 0usize;
                            for (idx, fr) in a.frames.iter().enumerate() {
                                let dt = fr.time.max(1);
                                if rem < dt {
                                    elem = idx;
                                    break;
                                }
                                rem -= dt;
                            }
                            f.change_anim_own(20, (elem + 1) as i32);
                        }
                    }
                }
                continue;
            }
            let root = f.root;
            let Some(owner) = self.idx(root) else {
                continue;
            };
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
                self.projectiles[i].drift = Drift {
                    loose: true,
                    side,
                    ..Drift::default()
                };
            }
        }
        for i in 0..self.explods.len() {
            let e = &self.explods[i];
            let held = e.bind_to.filter(|_| e.bind_time != 0);
            if e.screen || (e.drift.loose && held.is_none()) {
                continue;
            }
            let side = self
                .idx(held.unwrap_or(e.owner))
                .map_or(0.0, |i| self.lane_of(i));
            self.explods[i].drift = Drift {
                loose: true,
                side,
                ..Drift::default()
            };
        }
    }
}
