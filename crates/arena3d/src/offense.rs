use crate::angles::{heading, wrap};
use crate::clip::Clip;
use crate::event::EventKind;
use crate::fighter::{Fighter, State};
use crate::hits::strike;
use crate::intent::{Action, Intent};
use crate::moves::{Move, MoveId, PURSUIT_COST, SPECIAL_COST, WAVE_COST};
use crate::ring::Ring;
use crate::world::STEP;

const JUMP: f32 = 8.6;
const ANY: [Action; 6] = [Action::Special, Action::Light, Action::Heavy, Action::Wave, Action::Jump, Action::Dash];

impl Fighter {
    pub(crate) fn command(&mut self, rival: &mut Fighter, ring: &mut Ring, intent: &Intent) -> bool {
        let Some(action) = self.take(&ANY) else {
            return false;
        };
        match action {
            Action::Special => {
                if !self.spend(SPECIAL_COST, ring) {
                    return false;
                }
                self.attack(MoveId::Special, rival, ring);
                ring.emit(EventKind::Charge, self.id);
            }
            Action::Wave => {
                if !self.spend(WAVE_COST, ring) {
                    return false;
                }
                self.attack(MoveId::Wave, rival, ring);
            }
            Action::Light => self.attack(if self.sprint { MoveId::Rush } else { MoveId::Light1 }, rival, ring),
            Action::Heavy => self.attack(MoveId::Heavy, rival, ring),
            Action::Jump => self.leap([intent.x, intent.z], ring),
            Action::Dash => {
                if !self.pursue(rival, ring) {
                    self.dodge(rival, ring, intent);
                }
            }
        }
        true
    }

    fn spend(&mut self, cost: f32, ring: &mut Ring) -> bool {
        if self.energy < cost {
            ring.emit(EventKind::Denied, self.id);
            return false;
        }
        self.energy -= cost;
        true
    }

    pub(crate) fn leap(&mut self, toward: [f32; 2], ring: &mut Ring) {
        self.jumps += 1;
        let again = self.jumps > 1;
        self.vy = if again { JUMP * 0.88 } else { JUMP };
        self.y = self.y.max(0.002);
        let carry = if again { 5.5 } else { 4.6 };
        (self.vx, self.vz) = (toward[0] * carry, toward[1] * carry);
        self.enter(State::Air);
        self.play(Clip::JumpStart, 1.5, false, 0.14, 0.05);
        ring.emit(EventKind::Jump, self.id);
    }

    pub(crate) fn dodge(&mut self, rival: &Fighter, ring: &mut Ring, intent: &Intent) {
        if !self.grounded() && self.air_dodged == self.jumps {
            return;
        }
        self.air_dodged = if self.grounded() { -1 } else { self.jumps };
        let bearing = self.bearing(rival);
        let angle = if intent.amount() > 0.2 { intent.x.atan2(intent.z) } else { bearing };
        self.dodge_angle = angle;
        self.dodged = false;
        self.enter(State::Dodge);
        let relative = wrap(angle - bearing);
        self.forward = relative.abs() < 0.9;
        self.play(if self.forward { Clip::Slide } else { Clip::Hover }, 1.0, true, 0.0, 0.05);
        self.legs = if self.forward { 0.0 } else { relative.signum() * 0.5 };
        ring.emit(EventKind::Dodge, self.id);
    }

    pub(crate) fn pursue(&mut self, rival: &mut Fighter, ring: &mut Ring) -> bool {
        if rival.state != State::Launch || self.energy < PURSUIT_COST {
            return false;
        }
        self.energy -= PURSUIT_COST;
        ring.emit(EventKind::Vanish, self.id);
        let [x, z] = heading(rival.vx.atan2(rival.vz));
        self.x = rival.x + x * 1.5;
        self.z = rival.z + z * 1.5;
        self.y = (rival.y + 0.3).max(0.9);
        self.yaw = self.bearing(rival);
        (self.vx, self.vy, self.vz) = (0.0, 2.4, 0.0);
        rival.vx *= 0.15;
        rival.vz *= 0.15;
        rival.vy = rival.vy.max(3.0);
        self.jumps = 1;
        self.enter(State::Air);
        self.keep(Clip::Hover, 1.0, 0.0);
        ring.emit(EventKind::Appear, self.id);
        true
    }

    pub(crate) fn attack(&mut self, id: MoveId, rival: &Fighter, ring: &mut Ring) {
        let spec = id.spec();
        self.enter(State::Attack);
        self.move_id = Some(id);
        self.clip_time = spec.from;
        self.struck = 0;
        self.released = false;
        self.connected = false;
        self.legs = 0.0;
        if !spec.through {
            self.yaw = self.bearing(rival);
        }
        if spec.dive > 0.0 {
            self.vy = 3.0;
            self.drive(self.yaw, 4.0);
        } else {
            (self.vx, self.vz) = (0.0, 0.0);
        }
        self.play(spec.clip, if spec.charge > 0.0 { 0.0 } else { spec.speed }, false, spec.from, 0.06);
        ring.emit(EventKind::Attack(id), self.id);
    }

    pub(crate) fn on_attack(&mut self, rival: &mut Fighter, ring: &mut Ring) {
        let Some(spec) = self.spec() else {
            self.settle();
            return;
        };
        if self.t < spec.charge {
            self.turn(self.bearing(rival), 6.0);
            self.drift(20.0);
            return;
        }
        self.anim.speed = spec.speed;
        let before = self.clip_time;
        self.clip_time += spec.speed * STEP;
        self.advance(spec, rival, before);
        if let Some((kind, release)) = spec.shot {
            if !self.released && self.clip_time >= release {
                self.released = true;
                ring.shoot(self, rival, kind);
            }
        }
        for (index, &[start, stop]) in spec.active.iter().enumerate() {
            if self.clip_time >= start && before <= stop && self.struck & (1 << index) == 0 {
                strike(ring, self, rival, spec, index);
            }
            if self.state != State::Attack {
                return;
            }
        }
        if self.follow_up(spec, rival, ring) || self.clip_time < spec.end {
            return;
        }
        if let (Some((clip, rest)), true) = (spec.recover, self.grounded()) {
            self.enter(State::Recover);
            self.rest = rest;
            self.chain = spec.next.map(|(id, _)| id);
            self.play(clip, 1.5, false, 0.0, 0.08);
            return;
        }
        self.settle();
    }

    fn follow_up(&mut self, spec: &Move, rival: &mut Fighter, ring: &mut Ring) -> bool {
        if let Some((next, cancel)) = spec.next {
            if self.clip_time >= cancel && self.take(&[Action::Light]).is_some() {
                self.attack(next, rival, ring);
                return true;
            }
        }
        if self.connected && spec.jump_cancel && self.take(&[Action::Jump]).is_some() {
            self.leap(heading(self.yaw).map(|v| v * 0.25), ring);
            return true;
        }
        if self.connected && self.waiting() == Some(Action::Dash) && self.pursue(rival, ring) {
            self.buffer = None;
            return true;
        }
        false
    }

    fn advance(&mut self, spec: &Move, rival: &Fighter, before: f32) {
        if spec.dive > 0.0 {
            if self.clip_time > 0.34 && !self.grounded() {
                self.vy = -spec.dive;
            }
            if self.grounded() {
                self.drift(12.0);
            }
            return;
        }
        if spec.hover {
            self.vy = self.vy.max(-0.6);
        }
        let mut speed = (spec.clip.root_offset(self.clip_time) - spec.clip.root_offset(before)) / STEP;
        let gap = self.gap(rival);
        let first = spec.active.first().map(|window| window[0]);
        let opening = self.clip_time < first.unwrap_or(0.0) + 0.05;
        if spec.chase > 0.0 && opening && gap > spec.reach * 0.62 && gap < 5.2 {
            speed = speed.max(spec.chase);
        }
        if !spec.through && gap < 1.15 {
            speed = speed.min(0.0);
        }
        if self.clip_time < first.unwrap_or(0.2) {
            self.turn(self.bearing(rival), if spec.through { 6.0 } else { 12.0 });
        }
        self.drive(self.yaw, speed);
    }

    pub(crate) fn settle(&mut self) {
        if self.grounded() {
            self.enter(State::Idle);
        } else {
            self.enter(State::Air);
            self.keep(Clip::Hover, 1.0, 0.15);
        }
    }
}
