use crate::chardef::CharDef;
use crate::fighter::Fighter;
use crate::flags::asf;
use crate::input::{k, rel_dirs, InputHistory};
use crate::matchs::Match;

mod rising_moves;
mod sky_camera;

pub const SHORTEST: f32 = 3.0;
pub const LONGEST: f32 = 10.0;
const WEAKEST: f32 = 50.0;
const STRONGEST: f32 = 200.0;
pub(crate) const TAP_GAP: i32 = 14;
pub(crate) const FRESH_PRESS: i32 = 12;
const ARMED_TICKS: i32 = 30;
const BUTTON_WAIT: i32 = 6;
const LAUNCH_TICKS: i32 = 8;
const LAUNCH_SHARE: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SuperJump {
    armed: i32,
    flight: Option<Flight>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    reach: f32,
    floor: f32,
    drift: f32,
    state: i32,
    ticks: i32,
    held: bool,
    climbing: bool,
}

pub fn strength(def: &CharDef) -> f32 {
    (def.force() * def.c("data.life", 1000.0) / 1000.0) as f32
}

pub fn reach(def: &CharDef) -> f32 {
    let share = ((strength(def) - WEAKEST) / (STRONGEST - WEAKEST)).clamp(0.0, 1.0);
    SHORTEST + (LONGEST - SHORTEST) * share
}

pub fn commanded(history: &InputHistory) -> bool {
    let holds = |back: i32, dir: u32| {
        let t = history.tick - i64::from(back);
        t >= 0 && rel_dirs(history.at(t), history.face_at(t)) & dir != 0
    };
    let pressed = (0..=FRESH_PRESS)
        .take_while(|&back| holds(back, k::U))
        .count() as i32;
    (1..=FRESH_PRESS).contains(&pressed)
        && (pressed..pressed + TAP_GAP).any(|back| holds(back, k::D))
}

impl Fighter {
    pub fn super_jumping(&self) -> bool {
        self.super_jump.flight.is_some()
    }

    pub fn super_jump_climbing(&self) -> bool {
        self.super_jump.flight.is_some_and(|flight| flight.climbing)
    }

    pub(crate) fn outruns_air_jump(&self) -> bool {
        self.super_jumping() && self.vel.y < self.c("velocity.airjump.y", -8.1) * self.lscl
    }

    fn arm_super_jump(&mut self) {
        let grounded = matches!(self.state_type, 'S' | 'C') && self.move_type == 'I' && self.ctrl;
        let jump = &mut self.super_jump;
        jump.armed = if self.move_type == 'I' {
            (jump.armed - 1).max(0)
        } else {
            0
        };
        if (grounded || self.ducking()) && self.wants_super_jump() {
            self.super_jump.armed = ARMED_TICKS;
        }
    }

    fn wants_super_jump(&self) -> bool {
        !self.has_assert(asf::NOJUMP)
            && (!self.stride.steering && commanded(&self.history) || self.footwork.springs())
    }

    fn ducking(&self) -> bool {
        self.state_type == 'C' && self.move_type == 'I' && matches!(self.state_no, 10..=12)
    }

    fn springs_now(&self) -> bool {
        if !rising_moves::owned_by(&self.def) {
            return self.ducking() && self.wants_super_jump();
        }
        let idle = self.ducking() || self.state_no == 0 && self.ctrl;
        idle && self.super_jump.armed <= ARMED_TICKS - BUTTON_WAIT && !self.has_assert(asf::NOJUMP)
    }

    fn sideways(&self) -> f32 {
        let speed = |key: &str, d: f64| self.c(key, d) * self.lscl;
        let (ahead, back) = (
            speed("velocity.jump.fwd.x", 2.5),
            speed("velocity.jump.back.x", -2.55),
        );
        let tick = self.history.tick;
        let held = rel_dirs(self.history.at(tick), self.history.face_at(tick));
        if self.vel.x > 0.0 || self.vel.x == 0.0 && held & k::R != 0 {
            ahead
        } else if self.vel.x < 0.0 || held & k::L != 0 {
            back
        } else {
            0.0
        }
    }

    fn take_off(&mut self) {
        let jump_speed = self.c("velocity.jump.y", -8.4).abs() * self.lscl;
        let leaves =
            self.move_type == 'I' && jump_speed > 0.0 && self.vel.y < -jump_speed * LAUNCH_SHARE;
        if self.super_jump.armed == 0 || self.super_jumping() || !leaves {
            return;
        }
        let reach = reach(&self.def);
        let drift = self.sideways() * self.facing * reach.sqrt();
        self.super_jump = SuperJump {
            armed: 0,
            flight: Some(Flight {
                reach,
                floor: self.pos.y,
                drift,
                state: self.state_no,
                ticks: 0,
                held: true,
                climbing: true,
            }),
        };
    }

    pub(crate) fn soar(&mut self, gravity: f32) {
        self.take_off();
        let Some(mut flight) = self.super_jump.flight else {
            return;
        };
        flight.ticks += 1;
        let landed = flight.ticks > 2 && self.pos.y >= self.ground_level && self.vel.y >= 0.0;
        if landed || !self.alive {
            self.super_jump.flight = None;
            return;
        }
        if self.state_no != flight.state {
            flight.held &= flight.ticks <= LAUNCH_TICKS || matches!(self.state_no, 50 | 51);
            flight.state = self.state_no;
        }
        flight.held &= self.move_type == 'I';
        flight.climbing &= flight.held;
        if flight.climbing {
            let pull = self.c("movement.yaccel", 0.44) * self.lscl * gravity;
            let start = self.c("velocity.jump.y", -8.4) * self.lscl;
            let left = flight.reach * start * start - 2.0 * pull * (flight.floor - self.pos.y);
            flight.climbing = left > pull * pull;
            if flight.climbing {
                self.vel.y = -left.sqrt();
            }
        }
        if flight.held && flight.drift != 0.0 {
            let along = self.vel.x * self.facing;
            if along * flight.drift < 0.0 {
                flight.drift = 0.0;
            } else {
                self.vel.x = flight.drift * self.facing;
            }
        }
        self.super_jump.flight = Some(flight);
    }
}

impl Match {
    pub(crate) fn arm_super_jump(&mut self, i: usize) {
        let accepts = self.round_state == 2 || self.training;
        let f = &mut self.fighters[i];
        if f.is_helper {
            return;
        }
        if accepts {
            f.arm_super_jump();
        } else {
            f.super_jump.armed = 0;
        }
    }

    pub(crate) fn spring_from_crouch(&mut self, i: usize) {
        let f = &self.fighters[i];
        let held =
            f.ikemen.dizzy || f.ikemen.guard_break || (self.round_state != 2 && !self.training);
        if held || f.super_jump.armed == 0 || !f.springs_now() {
            return;
        }
        let own = f.def.clone();
        self.change_state(i, 40, own);
    }

    pub(crate) fn projectile_ceiling(&self, i: usize, ceiling: f32) -> f32 {
        let f = &self.fighters[i];
        if f.super_jumping() {
            ceiling.min(f.pos.y + ceiling)
        } else {
            ceiling
        }
    }
}
