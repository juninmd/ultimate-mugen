use super::RING_REACH;
use crate::matchs::{Match, Projectile};

const BLINK: f32 = 90.0;
const LEASH: f32 = 26.0;
const REAIM: f32 = 0.9;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drift {
    pub loose: bool,
    pub x: f32,
    pub side: f32,
    pub heading: f32,
}

impl Drift {
    fn launch(x: f32, owner: (f32, f32)) -> Drift {
        let (from, heading) = owner;
        Drift {
            loose: true,
            x,
            side: (x - from) * heading.tan(),
            heading,
        }
    }

    fn carry(&mut self, x: &mut f32) {
        let gone = *x - self.x;
        if gone.abs() < BLINK {
            *x = self.x + gone * self.heading.cos();
            self.side += gone * self.heading.sin();
        }
        self.x = *x;
    }

    fn misses(&self, x: f32, target: f32, target_side: f32, reach: f32) -> bool {
        let off =
            (target - x) * self.heading.sin() - (target_side - self.side) * self.heading.cos();
        off.abs() > reach
    }
}

impl Match {
    fn aim_of(&self, id: u32) -> (f32, f32) {
        self.idx(id).map_or((0.0, 0.0), |i| {
            (self.fighters[i].pos.x, self.fighters[i].drift.heading)
        })
    }

    pub(super) fn carry_loose(&mut self) {
        for i in 0..self.fighters.len() {
            if !self.fighters[i].is_helper {
                continue;
            }
            let owner = self.aim_of(self.fighters[i].root);
            let f = &mut self.fighters[i];
            if f.bind.is_some() || (f.pos.x - owner.0).abs() < LEASH {
                f.drift = Drift {
                    loose: false,
                    ..Drift::launch(f.pos.x, owner)
                };
            } else if f.drift.loose {
                f.drift.carry(&mut f.pos.x);
            } else {
                f.drift = Drift::launch(f.pos.x, owner);
            }
        }
        let mut projectiles = std::mem::take(&mut self.projectiles);
        for p in &mut projectiles {
            if p.drift.loose {
                p.drift.carry(&mut p.pos.x);
            } else {
                p.drift = Drift::launch(p.pos.x, self.aim_of(p.root));
            }
        }
        self.projectiles = projectiles;
        let mut explods = std::mem::take(&mut self.explods);
        for e in explods.iter_mut().filter(|e| !e.screen) {
            if e.bind_to.is_some() && e.bind_time != 0 {
                e.drift.loose = false;
            } else if e.drift.loose {
                e.drift.carry(&mut e.pos.x);
            } else {
                e.drift = Drift {
                    heading: 0.0,
                    ..Drift::launch(e.pos.x, (e.pos.x, 0.0))
                };
            }
        }
        self.explods = explods;
    }

    pub(super) fn carry_attackers(&mut self) {
        for i in self.root_indices() {
            let f = &mut self.fighters[i];
            if f.move_type != 'A' || f.bind.is_some() {
                f.drift.heading = 0.0;
                continue;
            }
            let heading = f.drift.heading;
            if heading == 0.0 {
                continue;
            }
            let gone = f.pos.x - f.drift.x;
            if !f.hitdef_active {
                f.drift.heading *= REAIM;
            }
            if gone == 0.0 || gone.abs() > BLINK {
                continue;
            }
            f.pos.x = f.drift.x + gone * heading.cos();
            if let Some(rival) = self.enemy(i, 0) {
                self.step_around(i, rival, gone * heading.sin());
            }
        }
    }

    pub(crate) fn ring_misses(&self, attacker: usize, target: usize) -> bool {
        if self.ring3d.is_none() {
            return false;
        }
        let (a, t) = (&self.fighters[attacker], &self.fighters[target]);
        a.drift
            .misses(a.pos.x, t.pos.x, t.drift.side, RING_REACH * a.lscl.max(1.0))
    }

    pub(crate) fn ring_shot_misses(&self, p: &Projectile, target: usize) -> bool {
        if self.ring3d.is_none() {
            return false;
        }
        let t = &self.fighters[target];
        let tall = Match::proj_boxes(p, 1)
            .iter()
            .map(|b| (b[3] - b[1]) * 0.5)
            .fold(0.0, f32::max);
        p.drift
            .misses(p.pos.x, t.pos.x, t.drift.side, RING_REACH.max(tall))
    }
}
