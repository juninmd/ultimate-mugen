use super::{Event, Match, Projectile};
use crate::fighter::V2;
use crate::input::k;

pub const BEAM_MIN_HITS: i32 = 5;
pub const BEAM_CLASH_TICKS: i32 = 240;
pub const BEAM_WIN: i32 = 100;
pub const BEAM_PUSH: i32 = 8;
pub const BEAM_BONUS_HITS: i32 = 2;
pub const BEAM_SHIFT_PER_POINT: f32 = 0.6;
pub const BEAM_MASH: u32 = k::A | k::B | k::C | k::X | k::Y | k::Z;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BeamClash {
    pub owners: [u32; 2],
    pub proj: [(u32, i32); 2],
    pub vel: [V2; 2],
    pub accel: [V2; 2],
    pub origin: [f32; 2],
    pub push_dir: f32,
    pub meter: i32,
    pub ticks: i32,
    pub held: [u32; 2],
    pub x: f32,
    pub y: f32,
}

impl BeamClash {
    pub fn holds(&self, p: &Projectile) -> bool {
        self.proj.contains(&(p.owner, p.id))
    }

    pub fn share(&self) -> f32 {
        (self.meter as f32 / BEAM_WIN as f32).clamp(-1.0, 1.0)
    }

    pub fn remaining(&self) -> i32 {
        (BEAM_CLASH_TICKS - self.ticks).max(0)
    }
}

pub fn is_beam(p: &Projectile) -> bool {
    !p.dying && !p.remove && p.hits >= BEAM_MIN_HITS
}

pub fn mash_presses(bits: u32, held: u32) -> i32 {
    (bits & BEAM_MASH & !held).count_ones() as i32
}

impl Match {
    pub(super) fn start_beam_clash(&mut self, a: usize, b: usize) -> bool {
        if self.beam_clash.is_some() {
            return false;
        }
        let (pa, pb) = (&self.projectiles[a], &self.projectiles[b]);
        if pa.priority != pb.priority || !is_beam(pa) || !is_beam(pb) || pa.facing == pb.facing {
            return false;
        }
        let (x, y) = ((pa.pos.x + pb.pos.x) / 2.0, (pa.pos.y + pb.pos.y) / 2.0);
        self.beam_clash = Some(BeamClash {
            owners: [pa.owner, pb.owner],
            proj: [(pa.owner, pa.id), (pb.owner, pb.id)],
            vel: [pa.vel, pb.vel],
            accel: [pa.accel, pb.accel],
            origin: [pa.pos.x, pb.pos.x],
            push_dir: pa.facing,
            x,
            y,
            ..Default::default()
        });
        for k in [a, b] {
            let p = &mut self.projectiles[k];
            p.vel = V2::default();
            p.accel = V2::default();
        }
        self.events.push(Event::Clash {
            a: self.projectiles[a].owner,
            b: self.projectiles[b].owner,
            x,
            y,
        });
        true
    }

    pub(super) fn beam_clash_step(&mut self, inputs: &[u32], paused: bool) {
        let Some(mut c) = self.beam_clash else { return };
        if paused {
            return;
        }
        let mut presses = [0i32; 2];
        for (slot, f) in self.fighters.iter().filter(|f| !f.is_helper).enumerate() {
            let bits = inputs.get(slot).copied().unwrap_or(0);
            for (s, press) in presses.iter_mut().enumerate() {
                if f.id == c.owners[s] {
                    *press = mash_presses(bits, c.held[s]);
                    c.held[s] = bits & BEAM_MASH;
                }
            }
        }
        c.meter = (c.meter + (presses[0] - presses[1]) * BEAM_PUSH).clamp(-BEAM_WIN, BEAM_WIN);
        c.ticks += 1;
        let idx = [self.clash_index(c.proj[0]), self.clash_index(c.proj[1])];
        if idx[0].is_none()
            || idx[1].is_none()
            || c.meter.abs() >= BEAM_WIN
            || c.ticks >= BEAM_CLASH_TICKS
        {
            self.beam_clash = None;
            self.finish_beam_clash(&c, idx);
            return;
        }
        let shift = c.meter as f32 * BEAM_SHIFT_PER_POINT * c.push_dir;
        for (s, i) in idx.into_iter().enumerate() {
            if let Some(i) = i {
                self.projectiles[i].pos.x = c.origin[s] + shift;
            }
        }
        c.x = (c.origin[0] + c.origin[1]) / 2.0 + shift;
        if self.shake_time <= 0 {
            self.shake_time = 2;
            self.shake_ampl = 1.5;
        }
        self.beam_clash = Some(c);
    }

    fn clash_index(&self, key: (u32, i32)) -> Option<usize> {
        self.projectiles
            .iter()
            .position(|p| (p.owner, p.id) == key && !p.remove && !p.dying)
    }

    fn finish_beam_clash(&mut self, c: &BeamClash, idx: [Option<usize>; 2]) {
        let winner = match c.meter.signum() {
            1 => Some(0),
            -1 => Some(1),
            _ => None,
        };
        let gt = self.game_time;
        for s in 0..2 {
            let Some(i) = idx[s] else { continue };
            let p = &mut self.projectiles[i];
            if winner == Some(s) || idx[1 - s].is_none() {
                p.vel = c.vel[s];
                p.accel = c.accel[s];
                if winner == Some(s) {
                    p.priority += 1;
                    p.hits += BEAM_BONUS_HITS;
                }
                continue;
            }
            let anim = if p.cancel_anim >= 0 {
                p.cancel_anim
            } else {
                p.rem_anim
            };
            Self::kill_proj(p, anim);
            let (owner, pid) = (p.owner, p.id);
            if let Some(o) = self.idx(owner) {
                self.fighters[o].proj_contacts.push(('x', pid, gt));
            }
        }
        if winner.is_some() {
            self.events.push(Event::Clash {
                a: c.owners[0],
                b: c.owners[1],
                x: c.x,
                y: c.y,
            });
        }
    }
}
