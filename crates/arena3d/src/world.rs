use crate::angles::heading;
use crate::event::{Event, EventKind};
use crate::fighter::{Fighter, State};
use crate::intent::Intent;
use crate::moves::{ARENA_RADIUS, FIGHTER_RADIUS, PILLAR_RADIUS};
use crate::ring::{Phase, Ring};
use std::f32::consts::TAU;

pub const STEP: f32 = 1.0 / 60.0;
pub const PILLARS: usize = 6;
const PILLAR_RING: f32 = 9.2;
const ROUND_TIME: f32 = 90.0;
const START_ENERGY: f32 = 30.0;
const CRUSH: i32 = 9;

#[derive(Clone, Copy, Debug)]
pub struct Pillar {
    pub id: usize,
    pub x: f32,
    pub z: f32,
    pub hp: i32,
}

impl Pillar {
    fn new(id: usize) -> Pillar {
        let [x, z] = heading((id as f32 + 0.5) / PILLARS as f32 * TAU).map(|v| v * PILLAR_RING);
        Pillar { id, x, z, hp: 2 }
    }

    pub fn standing(&self) -> bool {
        self.hp > 0
    }

    pub(crate) fn crack(&mut self, ring: &mut Ring, force: i32) {
        if !self.standing() {
            return;
        }
        self.hp -= force;
        ring.emit_arena(if self.standing() { EventKind::Chip { pillar: self.id } } else { EventKind::Break { pillar: self.id } });
    }
}

pub struct World {
    pub fighters: [Fighter; 2],
    pub ring: Ring,
    pub pillars: [Pillar; PILLARS],
    pub time: f32,
    pub winner: Option<usize>,
}

impl Default for World {
    fn default() -> Self {
        World::new()
    }
}

impl World {
    pub fn new() -> World {
        let mut world = World {
            fighters: [Fighter::new(0, 0, START_ENERGY, 0, 0.0, 4.0), Fighter::new(1, 0, START_ENERGY, 0, 0.0, -4.0)],
            ring: Ring::new(),
            pillars: std::array::from_fn(Pillar::new),
            time: ROUND_TIME,
            winner: None,
        };
        world.restart();
        world
    }

    pub fn restart(&mut self) {
        for (id, f) in self.fighters.iter_mut().enumerate() {
            *f = Fighter::new(id, f.wins, f.energy, f.anim.seq + 1, 0.0, if id == 0 { 4.0 } else { -4.0 });
        }
        self.ring.shots.clear();
        self.ring.freeze = 0.0;
        self.ring.slow = 0.0;
        self.ring.beaten = None;
        self.pillars = std::array::from_fn(Pillar::new);
        self.time = ROUND_TIME;
        self.winner = None;
        self.ring.emit_arena(EventKind::Restart);
    }

    pub fn drain(&mut self) -> std::vec::Drain<'_, Event> {
        self.ring.events.drain(..)
    }

    pub fn caster(&self) -> Option<usize> {
        self.fighters.iter().position(|f| f.charging().is_some())
    }

    pub fn step(&mut self, intents: [Intent; 2]) {
        if self.ring.freeze > 0.0 {
            self.ring.freeze -= STEP;
            for (f, intent) in self.fighters.iter_mut().zip(&intents) {
                f.remember(intent, 0.0);
            }
            return;
        }
        if self.ring.phase == Phase::Fight && !self.ring.training {
            self.time -= STEP;
            if self.time <= 0.0 {
                self.time_out();
            }
        }
        let caster = self.caster();
        for (id, intent) in intents.iter().enumerate() {
            if caster.is_none_or(|c| c == id) {
                let [a, b] = &mut self.fighters;
                let (me, rival) = if id == 0 { (a, b) } else { (b, a) };
                me.step(rival, &mut self.ring, intent);
            }
        }
        self.separate();
        for f in &mut self.fighters {
            contain(f, &mut self.ring, &mut self.pillars);
        }
        if caster.is_none() {
            self.ring.fly_all(&mut self.fighters, &mut self.pillars);
        }
        if let Some(beaten) = self.ring.beaten.take() {
            self.crown(1 - beaten);
        }
    }

    fn crown(&mut self, winner: usize) {
        self.winner = Some(winner);
        self.fighters[winner].wins += 1;
    }

    fn time_out(&mut self) {
        self.ring.phase = Phase::Over;
        let [a, b] = &self.fighters;
        let beaten = if a.hp == b.hp { None } else { Some(usize::from(b.hp < a.hp)) };
        self.ring.events.push(Event { kind: EventKind::Ko { timeout: true }, fighter: beaten });
        if let Some(beaten) = beaten {
            self.crown(1 - beaten);
        }
    }

    fn separate(&mut self) {
        let [a, b] = &mut self.fighters;
        let ghost = |f: &Fighter| f.spec().is_some_and(|m| m.through) || matches!(f.state, State::Down | State::Dodge | State::Ko);
        if (a.y - b.y).abs() > 1.4 || ghost(a) || ghost(b) {
            return;
        }
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let gap = dx.hypot(dz).max(0.001);
        let half = (FIGHTER_RADIUS * 2.0 - gap) * 0.5;
        if half <= 0.0 {
            return;
        }
        a.x -= dx / gap * half;
        a.z -= dz / gap * half;
        b.x += dx / gap * half;
        b.z += dz / gap * half;
    }
}

fn contain(f: &mut Fighter, ring: &mut Ring, pillars: &mut [Pillar]) {
    for pillar in pillars.iter_mut() {
        if !pillar.standing() || f.y > 2.6 {
            continue;
        }
        let (dx, dz) = (f.x - pillar.x, f.z - pillar.z);
        let gap = dx.hypot(dz).max(0.001);
        let reach = PILLAR_RADIUS + FIGHTER_RADIUS;
        if gap >= reach {
            continue;
        }
        if f.state == State::Launch && f.vx.hypot(f.vz) > 4.5 {
            pillar.crack(ring, CRUSH);
            slam(f, ring, [dx / gap, dz / gap], 45.0);
        }
        f.x = pillar.x + dx / gap * reach;
        f.z = pillar.z + dz / gap * reach;
    }
    let away = f.x.hypot(f.z);
    if away <= ARENA_RADIUS {
        return;
    }
    let (nx, nz) = (f.x / away, f.z / away);
    f.x = nx * ARENA_RADIUS;
    f.z = nz * ARENA_RADIUS;
    let outward = f.vx * nx + f.vz * nz;
    if f.state == State::Launch && outward > 4.0 && !f.walled {
        f.walled = true;
        slam(f, ring, [-nx, -nz], 55.0);
        ring.emit(EventKind::Wall, f.id);
    } else if outward > 0.0 {
        f.vx -= nx * outward;
        f.vz -= nz * outward;
    }
}

fn slam(f: &mut Fighter, ring: &mut Ring, normal: [f32; 2], damage: f32) {
    (f.vx, f.vy, f.vz) = (normal[0] * 3.2, 5.4, normal[1] * 3.2);
    ring.hurt(f, damage);
    ring.freeze = 0.08;
    ring.emit(EventKind::Slam, f.id);
}
