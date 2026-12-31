use super::{quality, Kind, Vfx, P};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const DUST: [f32; 3] = [0.88, 0.86, 0.82];
const AIR: [f32; 3] = [0.82, 0.92, 1.0];
const TRAIL_PERIOD: u32 = 2;

impl Vfx {
    pub(super) fn super_jumps(&mut self, m: &Match) {
        self.launched.resize(m.fighters.len(), false);
        for (i, f) in m.fighters.iter().enumerate().filter(|(_, f)| !f.is_helper) {
            let flying = f.super_jumping();
            if flying && !self.launched[i] {
                self.super_jump_launch(f);
            }
            self.launched[i] = flying;
            if flying && f.super_jump_climbing() && self.tick.is_multiple_of(TRAIL_PERIOD) {
                self.climb_streak(f);
            }
        }
    }

    fn super_jump_launch(&mut self, f: &Fighter) {
        let (x, floor) = (f.pos.x - f.vel.x * f.facing, f.pos.y - f.vel.y + f.lane);
        self.dust(x, floor, quality::count(14), 3.0, 0.7, DUST);
        self.ring(x, floor - 1.0, 64.0, 0.32, 2.0, AIR);
        self.ring(x, floor - 1.0, 110.0, 0.45, 1.2, AIR);
        self.sfx.push("dash");
        self.trauma = (self.trauma + 0.16).min(0.7);
    }

    fn climb_streak(&mut self, f: &Fighter) {
        let heading = f.vel.y.atan2(f.vel.x * f.facing);
        for _ in 0..quality::count(2) {
            let (x, y) = (
                f.pos.x + self.rr(-16.0, 16.0),
                f.pos.y + f.lane - self.rr(0.0, f.height_top()),
            );
            let size = self.rr(26.0, 58.0);
            self.parts.push(P {
                k: Kind::Slash,
                x,
                y,
                vx: 0.0,
                vy: 0.0,
                g: 0.0,
                life: 0.2,
                max: 0.2,
                size,
                col: AIR,
                rot: heading + std::f32::consts::PI,
                vrot: 0.0,
                priority: self.priority,
            });
        }
    }
}
