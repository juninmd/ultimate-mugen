use super::{ObjectEvent, SHAKE_TICKS};
use crate::fighter::GetHitVars;
use crate::matchs::Match;

const SLAM_SPEED_X: f32 = 2.6;
const SLAM_SPEED_Y: f32 = 3.2;
const CHAIN_FUSE_TICKS: i32 = 8;

impl Match {
    pub(super) fn step_fuses(&mut self) {
        let len = self.objects.breakables.len();
        for bi in 0..len {
            let detonate = {
                let b = &mut self.objects.breakables[bi];
                if b.broken || b.fuse <= 0 {
                    false
                } else {
                    b.fuse -= 1;
                    b.shake = b.shake.max(2);
                    b.fuse == 0
                }
            };
            if detonate {
                let (bx, life, by) = {
                    let b = &self.objects.breakables[bi];
                    (b.x, b.life.max(1.0), b.fuse_by)
                };
                self.damage_breakable(bi, life + 1.0, (bx, -26.0), by);
            }
        }
    }

    pub(super) fn slam_breakables(&mut self) {
        for fi in 0..self.fighters.len() {
            let f = &self.fighters[fi];
            if f.destroyed || f.is_helper || f.ikemen.standby {
                continue;
            }
            let knocked = f.move_type == 'H' || f.ghv.fall;
            let vx = f.vel.x.abs();
            let vy = f.vel.y.abs();
            if !knocked || (vx < SLAM_SPEED_X && vy < SLAM_SPEED_Y) {
                continue;
            }
            let (fx, fy) = (f.pos.x, f.pos.y);
            let damage = (vx * 16.0 + vy * 12.0).clamp(55.0, 150.0);
            let mut hit_any = false;
            for bi in 0..self.objects.breakables.len() {
                let b = &self.objects.breakables[bi];
                if b.broken || b.rehit > 0 || !self.object_in_reach(fi, b.lane, b.depth) {
                    continue;
                }
                if (fx - b.x).abs() <= b.half_width + 16.0 && fy <= 4.0 && fy >= -b.height - 20.0 {
                    self.damage_breakable(bi, damage, (b.x, fy.min(-24.0)), fi);
                    hit_any = true;
                }
            }
            if hit_any {
                self.fighters[fi].vel.x *= 0.72;
            }
        }
    }

    pub(super) fn trigger_blast(
        &mut self,
        x: f32,
        lane: f32,
        radius: f32,
        damage: f32,
        launch: [f32; 2],
        attacker: usize,
    ) {
        self.objects.emit(ObjectEvent::Blast {
            x,
            lane,
            radius,
            damage,
        });
        self.shake_with_dir(12, 10.0, 4.5, 0.0, 0);
        for fi in 0..self.fighters.len() {
            let f = &self.fighters[fi];
            if f.destroyed || f.is_helper || f.ikemen.standby || !f.alive {
                continue;
            }
            let dx = f.pos.x - x;
            if dx.abs() > radius || f.pos.y < -radius {
                continue;
            }
            if !self.object_in_reach(fi, lane, 24.0) {
                continue;
            }
            let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            let falloff = (1.0 - (dx.abs() / radius.max(1.0)) * 0.45).clamp(0.45, 1.0);
            let floor = self.hazard_floor(fi);
            let f = &mut self.fighters[fi];
            if damage > 0.0 {
                f.life = (f.life - damage * falloff).max(floor);
            }
            if launch[0] != 0.0 || launch[1] != 0.0 {
                self.launch_fighter(fi, dir * launch[0].abs() * falloff, launch[1] * falloff);
            }
        }
        let reach = radius * 1.15;
        let splash = damage.max(45.0);
        let len = self.objects.breakables.len();
        for bi in 0..len {
            let (in_range, is_hazard, bx) = {
                let b = &self.objects.breakables[bi];
                if b.broken {
                    (false, false, 0.0)
                } else {
                    let dx = (b.x - x).abs();
                    let dl = (b.lane - lane).abs();
                    (
                        dx <= reach + b.half_width && dl <= 24.0 + b.depth,
                        b.blast_radius > 0.0,
                        b.x,
                    )
                }
            };
            if !in_range {
                continue;
            }
            if is_hazard {
                let b = &mut self.objects.breakables[bi];
                if b.fuse == 0 {
                    b.fuse = CHAIN_FUSE_TICKS;
                    b.fuse_by = attacker;
                    b.shake = SHAKE_TICKS;
                }
            } else if self.objects.breakables[bi].rehit == 0 {
                self.damage_breakable(bi, splash, (bx, -26.0), attacker);
            }
        }
    }

    pub(crate) fn launch_fighter(&mut self, fi: usize, vx: f32, vy: f32) {
        let f = &mut self.fighters[fi];
        f.vel.x = vx;
        f.vel.y = vy;
        f.hit_shake = f.hit_shake.max(6);
        if vy < -0.5 {
            let def = f.def.clone();
            f.ghv = GetHitVars::default();
            f.ghv.fall = true;
            f.ghv.yaccel = f.c("movement.yaccel", 0.44);
            f.ghv.xvel = vx;
            f.ghv.yvel = vy;
            f.ctrl = false;
            f.move_type = 'H';
            self.change_state(fi, 5030, def);
        }
    }
}
