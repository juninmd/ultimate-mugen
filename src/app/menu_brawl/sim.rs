use super::*;

impl MenuBrawl {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % 10_000) as f32 / 10_000.0
    }

    fn duration(&self, id: &str, anim: i32) -> f32 {
        self.loaded
            .get(id)
            .and_then(|l| l.def.anims.get(&anim))
            .map_or(0.4, |a| a.total_time.max(8) as f32 / 60.0)
    }

    fn standing(&self, i: usize) -> bool {
        matches!(
            self.fighters[i].phase,
            Phase::Idle | Phase::Walk | Phase::Strike | Phase::Hurt
        )
    }

    fn nearest_foe(&self, i: usize) -> Option<usize> {
        let me = &self.fighters[i];
        (0..self.fighters.len())
            .filter(|&j| j != i && self.standing(j))
            .min_by(|&a, &b| {
                let da = (self.fighters[a].x - me.x).abs()
                    + (self.fighters[a].lane - me.lane).abs() * 90.0;
                let db = (self.fighters[b].x - me.x).abs()
                    + (self.fighters[b].lane - me.lane).abs() * 90.0;
                da.total_cmp(&db)
            })
    }

    fn land_hit(&mut self, attacker: usize, victim: usize) {
        let (ax, face, lane) = (
            self.fighters[attacker].x,
            self.fighters[attacker].face,
            self.fighters[victim].lane,
        );
        let v = &mut self.fighters[victim];
        v.taken += 1;
        v.face = -face;
        v.t = 0.0;
        v.phase = if v.taken % 3 == 0 {
            Phase::Fall
        } else {
            Phase::Hurt
        };
        v.x = (v.x + face * 16.0).clamp(X_MIN, X_MAX);
        let (sx, sy) = ((ax + v.x) * 0.5, GROUND + lane * LANE_DEPTH - HEIGHT * 0.6);
        self.sparks.push(Spark {
            x: sx,
            y: sy,
            t: 0.0,
        });
    }

    pub(in crate::app) fn step(&mut self, dt: f32) {
        for s in &mut self.sparks {
            s.t += dt;
        }
        self.sparks.retain(|s| s.t < 0.2);
        for i in 0..self.fighters.len() {
            self.fighters[i].t += dt;
            match self.fighters[i].phase {
                Phase::Idle => {
                    if self.fighters[i].t >= self.fighters[i].pause {
                        if let Some(foe) = self.nearest_foe(i) {
                            self.fighters[i].foe = foe;
                            self.fighters[i].phase = Phase::Walk;
                        }
                    }
                }
                Phase::Walk => self.walk(i, dt),
                Phase::Strike => self.strike(i),
                Phase::Hurt => self.settle(i, 0.32, Phase::Idle),
                Phase::Fall => {
                    let f = &mut self.fighters[i];
                    f.x = (f.x - f.face * 90.0 * (1.0 - f.t).max(0.0) * dt).clamp(X_MIN, X_MAX);
                    let fall = self.duration(self.fighters[i].id, 5050);
                    self.settle(i, fall, Phase::Lie);
                }
                Phase::Lie => self.settle(i, 1.1, Phase::Rise),
                Phase::Rise => self.settle(i, 0.5, Phase::Idle),
            }
        }
    }

    fn settle(&mut self, i: usize, after: f32, next: Phase) {
        if self.fighters[i].t >= after {
            let pause = 0.1 + self.rand() * 0.4;
            let f = &mut self.fighters[i];
            f.phase = next;
            f.t = 0.0;
            f.pause = pause;
        }
    }

    fn walk(&mut self, i: usize, dt: f32) {
        let foe = self.fighters[i].foe;
        if !self.standing(foe) {
            self.fighters[i].phase = Phase::Idle;
            self.fighters[i].t = 0.0;
            return;
        }
        let (fx, fl) = (self.fighters[foe].x, self.fighters[foe].lane);
        let pick = (self.rand() * 3.0) as usize;
        let f = &mut self.fighters[i];
        let dx = fx - f.x;
        f.face = if dx >= 0.0 { 1.0 } else { -1.0 };
        f.lane += (fl - f.lane).clamp(-0.6 * dt, 0.6 * dt);
        if dx.abs() > REACH {
            f.x = (f.x + f.face * WALK_SPEED * dt).clamp(X_MIN, X_MAX);
        } else if (fl - f.lane).abs() < 0.2 {
            let strikes = self.loaded.get(f.id).map_or(0, |l| l.strikes.len());
            f.strike = if strikes == 0 {
                0
            } else {
                self.loaded[f.id].strikes[pick % strikes]
            };
            f.phase = Phase::Strike;
            f.t = 0.0;
            f.landed = false;
        }
    }

    fn strike(&mut self, i: usize) {
        let (id, no, t, landed, foe) = {
            let f = &self.fighters[i];
            (f.id, f.strike, f.t, f.landed, f.foe)
        };
        let len = self.duration(id, no);
        if !landed && t >= len * 0.4 {
            self.fighters[i].landed = true;
            let close = (self.fighters[foe].x - self.fighters[i].x).abs() < REACH * 1.5;
            if close && self.standing(foe) {
                self.land_hit(i, foe);
            }
        }
        if t >= len {
            self.settle(i, 0.0, Phase::Idle);
        }
    }
}
