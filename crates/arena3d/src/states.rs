use crate::angles::wrap;
use crate::clip::Clip;
use crate::fighter::{Fighter, State};
use crate::intent::{Action, Intent};
use crate::moves::MoveId;
use crate::ring::{Phase, Ring};
use crate::world::STEP;
use std::f32::consts::PI;

const RUN: f32 = 6.2;
const SPRINT: f32 = 10.2;
const DODGE_TIME: f32 = 0.36;
const DODGE_SPEED: f32 = 12.0;

impl Fighter {
    pub(crate) fn act(&mut self, rival: &mut Fighter, ring: &mut Ring, intent: &Intent) {
        match self.state {
            State::Idle => self.on_idle(rival, ring, intent),
            State::Guard => self.on_guard(rival, ring, intent),
            State::Air => self.on_air(rival, ring, intent),
            State::Dodge => self.on_dodge(rival, ring, intent),
            State::Attack => self.on_attack(rival, ring),
            State::Recover => self.on_recover(rival, ring),
            State::Hurt | State::Stagger => {
                self.drift(if self.state == State::Hurt { 7.0 } else { 9.0 });
                if self.t >= self.stun {
                    self.settle();
                }
            }
            State::Launch => self.drift(0.5),
            State::Down => self.on_down(ring),
            State::Rise => {
                self.drift(12.0);
                if self.t >= 0.62 {
                    self.invulnerable = 0.25;
                    self.enter(State::Idle);
                }
            }
            State::Ko => self.drift(4.0),
            State::Pose => self.drift(12.0),
        }
    }

    fn on_idle(&mut self, rival: &mut Fighter, ring: &mut Ring, intent: &Intent) {
        self.turn(self.bearing(rival), 14.0);
        if self.command(rival, ring, intent) {
            return;
        }
        if intent.guard {
            self.enter(State::Guard);
            self.guard_time = 0.0;
            self.play(Clip::Block, 0.0, false, 0.3, 0.06);
            return;
        }
        let amount = intent.amount();
        self.sprint = self.sprint && intent.dash_held && amount > 0.4;
        let speed = if self.sprint { SPRINT } else { RUN };
        let moving = amount > 0.05;
        let grip = 1.0 - (-(if moving { 16.0 } else { 13.0 }) * STEP).exp();
        self.vx += (intent.x * speed - self.vx) * grip;
        self.vz += (intent.z * speed - self.vz) * grip;
        self.landing = (self.landing - STEP).max(0.0);
        if moving {
            self.walk(intent, speed * amount);
        } else {
            self.legs = 0.0;
            if self.landing <= 0.0 {
                self.keep(Clip::Idle, 1.0, 0.18);
            }
        }
    }

    fn walk(&mut self, intent: &Intent, speed: f32) {
        let mut angle = wrap(intent.x.atan2(intent.z) - self.yaw);
        let mut direction = 1.0;
        if angle.abs() > 1.75 {
            angle = wrap(angle + PI);
            direction = -1.0;
        }
        self.legs = angle;
        if self.sprint {
            self.keep(Clip::Sprint, 1.25 * direction, 0.12);
        } else {
            self.keep(Clip::Jog, direction * speed / 4.6, 0.14);
        }
    }

    fn on_guard(&mut self, rival: &mut Fighter, ring: &mut Ring, intent: &Intent) {
        self.guard_time += STEP;
        self.legs = 0.0;
        self.turn(self.bearing(rival), 9.0);
        self.drift(12.0);
        if self.t <= self.block_stun {
            return;
        }
        self.block_stun = 0.0;
        if self.waiting() == Some(Action::Dash) || !intent.guard {
            self.enter(State::Idle);
            self.command(rival, ring, intent);
        }
    }

    fn on_air(&mut self, rival: &mut Fighter, ring: &mut Ring, intent: &Intent) {
        self.turn(self.bearing(rival), 8.0);
        self.vx += intent.x * 16.0 * STEP;
        self.vz += intent.z * 16.0 * STEP;
        self.drift(1.6);
        self.legs = 0.0;
        match self.take(&[Action::Light, Action::Heavy, Action::Jump, Action::Dash]) {
            Some(Action::Light) => self.attack(MoveId::AirLight, rival, ring),
            Some(Action::Heavy) => self.attack(MoveId::AirHeavy, rival, ring),
            Some(Action::Jump) if self.jumps < 2 => self.leap([intent.x, intent.z], ring),
            Some(Action::Dash) => {
                if !self.pursue(rival, ring) {
                    self.dodge(rival, ring, intent);
                }
            }
            _ => {}
        }
    }

    fn on_dodge(&mut self, rival: &Fighter, ring: &mut Ring, intent: &Intent) {
        self.turn(if self.forward { self.dodge_angle } else { self.bearing(rival) }, 18.0);
        self.drive(self.dodge_angle, DODGE_SPEED * (1.0 - 0.55 * (self.t / DODGE_TIME)));
        if !self.grounded() {
            self.vy = 0.3;
        }
        if self.forward && self.grounded() && self.take(&[Action::Light]).is_some() {
            self.attack(MoveId::Rush, rival, ring);
            return;
        }
        if self.t < DODGE_TIME {
            return;
        }
        self.sprint = intent.dash_held;
        self.vx *= 0.5;
        self.vz *= 0.5;
        self.settle();
    }

    fn on_recover(&mut self, rival: &Fighter, ring: &mut Ring) {
        self.drift(14.0);
        let light = self.waiting() == Some(Action::Light);
        match self.chain {
            Some(next) if light => {
                self.buffer = None;
                self.attack(next, rival, ring);
            }
            _ if self.t > self.rest || (self.t > 0.08 && !light && self.buffer.is_some()) => self.settle(),
            _ => {}
        }
    }

    fn on_down(&mut self, ring: &Ring) {
        self.drift(9.0);
        if (ring.phase == Phase::Over && self.hp <= 0.0) || self.t < 0.42 {
            return;
        }
        self.enter(State::Rise);
        self.juggle = 0;
        self.bounced = false;
        self.play(Clip::GetUp, 2.1, false, 0.1, 0.12);
    }
}
