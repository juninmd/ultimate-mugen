use crate::clip::Clip;
use crate::event::EventKind;
use crate::fighter::{Fighter, State};
use crate::ring::Ring;
use crate::world::STEP;

const GRAVITY: f32 = 21.0;

impl Fighter {
    pub(crate) fn travel(&mut self, ring: &mut Ring) {
        if !self.grounded() || self.vy > 0.0 {
            let weight = if self.state == State::Launch { 0.85 + self.juggle as f32 * 0.09 } else { 1.0 };
            self.vy -= GRAVITY * weight * STEP;
            self.y += self.vy * STEP;
            if self.y <= 0.0 {
                self.touchdown(ring);
            }
        }
        self.x += self.vx * STEP;
        self.z += self.vz * STEP;
    }

    fn touchdown(&mut self, ring: &mut Ring) {
        let speed = -self.vy;
        self.y = 0.0;
        self.vy = 0.0;
        self.jumps = 0;
        match self.state {
            State::Launch => {
                ring.emit(EventKind::Ground { power: speed }, self.id);
                if speed > 11.0 && !self.bounced {
                    self.bounced = true;
                    self.vy = 5.2;
                    self.y = 0.002;
                    return;
                }
                self.enter(State::Down);
                self.vx *= 0.35;
                self.vz *= 0.35;
            }
            State::Air => {
                ring.emit(EventKind::Land, self.id);
                self.enter(State::Idle);
                self.play(Clip::JumpLand, 1.8, false, 0.1, 0.05);
                self.landing = 0.2;
            }
            State::Attack if self.spec().is_some_and(|m| m.dive > 0.0) => ring.emit(EventKind::Ground { power: 14.0 }, self.id),
            _ => {}
        }
    }
}
