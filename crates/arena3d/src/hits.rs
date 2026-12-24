use crate::angles::{heading, wrap};
use crate::clip::Clip;
use crate::event::EventKind;
use crate::fighter::{Fighter, State};
use crate::moves::{Hit, Move, FIGHTER_RADIUS};
use crate::ring::Ring;
use std::f32::consts::PI;

const PARRY: f32 = 0.16;
const GUARD_ARC: f32 = 1.75;
const BEHIND_ARC: f32 = 1.1;

pub(crate) struct Source {
    pub at: [f32; 2],
    pub angle: f32,
    pub melee: bool,
}

pub(crate) fn strike(ring: &mut Ring, attacker: &mut Fighter, target: &mut Fighter, spec: &Move, index: usize) {
    let gap = attacker.gap(target);
    if gap > spec.reach + FIGHTER_RADIUS || (target.y - attacker.y).abs() > 1.7 {
        return;
    }
    let angle = attacker.bearing(target);
    if gap > 0.9 && wrap(angle - attacker.yaw).abs() > spec.arc / 2.0 {
        return;
    }
    attacker.struck |= 1 << index;
    let last = index + 1 == spec.active.len();
    let hit = spec.finisher.filter(|_| last).unwrap_or(spec.hit);
    let source = Source { at: [attacker.x, attacker.z], angle, melee: true };
    land(ring, attacker, target, &hit, &source);
}

pub(crate) fn land(ring: &mut Ring, attacker: &mut Fighter, target: &mut Fighter, hit: &Hit, source: &Source) -> bool {
    if target.safe() {
        if target.state == State::Dodge && !target.dodged {
            target.dodged = true;
            target.gain(12.0);
            ring.slow = 0.45;
            ring.emit(EventKind::Perfect, target.id);
        }
        return false;
    }
    let at = if source.melee {
        [(attacker.x + target.x * 2.0) / 3.0, target.center(), (attacker.z + target.z * 2.0) / 3.0]
    } else {
        [target.x, target.center(), target.z]
    };
    if guards(target, source) {
        block(ring, attacker, target, hit, source, at);
        return true;
    }
    let behind = wrap(source.angle - target.yaw).abs() < BEHIND_ARC;
    attacker.combo = if attacker.combo_timer > 0.0 { attacker.combo + 1 } else { 1 };
    attacker.combo_timer = 1.3;
    attacker.connected = true;
    let scale = (1.0 - (attacker.combo - 1) as f32 * 0.07).max(0.35) * if behind { 1.25 } else { 1.0 };
    let damage = (hit.damage * scale).round();
    attacker.gain(hit.energy);
    target.gain(damage * 0.06);
    ring.freeze = hit.stop;
    target.yaw = wrap(source.angle + PI);
    target.legs = 0.0;
    target.buffer = None;
    let airborne = !target.grounded() || target.state == State::Launch;
    match hit.lift {
        Some(lift) if lift > 5.0 || hit.knock > 4.0 || airborne => launch(target, hit.knock, lift, source.angle),
        _ if airborne => launch(target, 1.5, 4.0, source.angle),
        _ => flinch(ring, target, hit, source.angle),
    }
    ring.emit(EventKind::Hit { target: target.id, at, damage, behind, power: hit.stop, angle: source.angle }, attacker.id);
    ring.hurt(target, damage);
    true
}

fn guards(target: &Fighter, source: &Source) -> bool {
    let from = (source.at[0] - target.x).atan2(source.at[1] - target.z);
    target.state == State::Guard && wrap(from - target.yaw).abs() < GUARD_ARC
}

fn block(ring: &mut Ring, attacker: &mut Fighter, target: &mut Fighter, hit: &Hit, source: &Source, at: [f32; 3]) {
    if target.guard_time < PARRY {
        target.gain(18.0);
        target.guard_time = 0.0;
        ring.freeze = 0.16;
        ring.slow = 0.35;
        if source.melee {
            stagger(attacker, 0.95, 4.0, source.angle + PI);
        }
        ring.emit(EventKind::Parry { at }, target.id);
        return;
    }
    target.guard -= hit.guard;
    ring.freeze = hit.stop * 0.6;
    if target.guard <= 0.0 {
        target.guard = 60.0;
        stagger(target, 1.25, 5.0, source.angle);
        ring.emit(EventKind::Crush { at }, target.id);
        return;
    }
    target.drive(source.angle, (2.5 + hit.guard * 0.07).min(7.0));
    target.block_stun = target.t + 0.16;
    attacker.gain(3.0);
    ring.emit(EventKind::Block { at }, target.id);
    ring.hurt(target, (hit.damage * 0.08).round());
}

fn stagger(f: &mut Fighter, stun: f32, push: f32, angle: f32) {
    f.enter(State::Stagger);
    f.stun = stun;
    f.drive(angle, push * 2.0);
    f.play(Clip::GuardBreak, 1.07 / stun, false, 0.0, 0.05);
}

fn flinch(ring: &mut Ring, f: &mut Fighter, hit: &Hit, angle: f32) {
    f.enter(State::Hurt);
    f.stun = hit.stun;
    f.drive(angle, hit.push * 2.0);
    ring.head_hit = !ring.head_hit;
    let (clip, length) = if ring.head_hit { (Clip::HitHead, 0.43) } else { (Clip::HitChest, 0.33) };
    f.play(clip, length / hit.stun, false, 0.0, 0.03);
}

fn launch(f: &mut Fighter, knock: f32, lift: f32, angle: f32) {
    if f.state != State::Launch {
        f.juggle = 0;
        f.walled = false;
        f.bounced = false;
    }
    f.juggle += 1;
    f.enter(State::Launch);
    let [x, z] = heading(angle);
    (f.vx, f.vy, f.vz) = (x * knock, lift, z * knock);
    f.y = f.y.max(0.002);
    f.play(Clip::Launched, 0.55, false, 0.1, 0.05);
}
