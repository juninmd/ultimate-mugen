use crate::angles::wrap;
use crate::cpu::{Cpu, Level};
use crate::event::{Event, EventKind};
use crate::fighter::{Fighter, State};
use crate::intent::Intent;
use crate::ring::Phase;
use crate::world::{World, STEP};

pub const ENTRANCE: f32 = 1.5;
pub const ROUNDS: u32 = 2;
const SLOW_PACE: f32 = 0.32;
const KO_SLOW: f32 = 1.3;
const REST: f32 = 3.6;
const APPLAUSE: f32 = 1.5;
const LONGEST_FRAME: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Round(u32),
    Fight,
    Ko,
    Time,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub at: [f32; 3],
    pub yaw: f32,
    pub legs: f32,
}

impl Place {
    fn of(f: &Fighter) -> Place {
        Place { at: [f.x, f.y, f.z], yaw: f.yaw, legs: f.legs }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beat {
    pub real: f32,
    pub dt: f32,
    pub frozen: bool,
}

pub struct Bout {
    pub world: World,
    pub clock: f32,
    pub round: u32,
    pub champion: Option<usize>,
    pub calls: Vec<Call>,
    pub events: Vec<Event>,
    pub demo: bool,
    cpus: [Option<Cpu>; 2],
    before: [Place; 2],
    pending: Intent,
    carry: f32,
}

impl Bout {
    fn build(cpus: [Option<Cpu>; 2], demo: bool) -> Bout {
        let world = World::new();
        let before = [0, 1].map(|i| Place::of(&world.fighters[i]));
        Bout { world, clock: 0.0, round: 1, champion: None, calls: Vec::new(), events: Vec::new(), demo, cpus, before, pending: Intent::default(), carry: 0.0 }
    }

    pub fn versus(level: Level, seed: u32) -> Bout {
        let mut bout = Bout::build([None, Some(Cpu::new(level, seed))], false);
        bout.world.ring.training = level == Level::Training;
        bout.calls.push(Call::Round(1));
        bout
    }

    pub fn exhibition(seed: u32) -> Bout {
        let mut bout = Bout::build([1, 2].map(|k| Some(Cpu::new(Level::Normal, seed.wrapping_mul(31).wrapping_add(k)))), true);
        bout.world.ring.phase = Phase::Fight;
        bout
    }

    pub fn skip_entrance(&mut self) {
        if self.world.ring.phase == Phase::Ready {
            self.clock = self.clock.max(ENTRANCE * 2.0);
        }
    }

    pub fn advance(&mut self, real: f32, intent: Intent) -> Beat {
        let real = real.clamp(0.0, LONGEST_FRAME);
        let pace = if self.world.ring.slow > 0.0 { SLOW_PACE } else { 1.0 };
        self.world.ring.slow = (self.world.ring.slow - real).max(0.0);
        self.hold(intent);
        self.phase(real);
        self.carry += real * pace;
        while self.carry >= STEP {
            self.carry -= STEP;
            self.tick();
        }
        self.applaud();
        let frozen = self.world.ring.freeze > 0.0;
        Beat { real, dt: if frozen { 0.0 } else { real * pace }, frozen }
    }

    pub fn place(&self, id: usize) -> Place {
        let (from, f) = (self.before[id], &self.world.fighters[id]);
        let k = if (f.x - from.at[0]).hypot(f.z - from.at[2]) > 1.0 { 1.0 } else { self.carry / STEP };
        let to = Place::of(f);
        let mut at: [f32; 3] = std::array::from_fn(|i| from.at[i] + (to.at[i] - from.at[i]) * k);
        if f.state == State::Launch {
            at[1] += 0.35;
        }
        Place { at, yaw: from.yaw + wrap(to.yaw - from.yaw) * k, legs: to.legs }
    }

    fn hold(&mut self, new: Intent) {
        let old = self.pending;
        self.pending = Intent {
            light: old.light || new.light,
            heavy: old.heavy || new.heavy,
            wave: old.wave || new.wave,
            special: old.special || new.special,
            jump: old.jump || new.jump,
            dash: old.dash || new.dash,
            ..new
        };
    }

    fn phase(&mut self, real: f32) {
        self.clock += real;
        match self.world.ring.phase {
            Phase::Ready if self.clock > ENTRANCE * 2.0 => {
                self.world.ring.phase = Phase::Fight;
                self.calls.push(Call::Fight);
            }
            Phase::Over if self.clock > REST => self.close(),
            _ => {}
        }
    }

    fn close(&mut self) {
        let champion = self.world.fighters.iter().position(|f| f.wins >= ROUNDS);
        if champion.is_some() && !self.demo {
            self.champion = champion;
            return;
        }
        if self.demo {
            self.world.fighters.iter_mut().for_each(|f| f.wins = 0);
        }
        self.world.restart();
        self.world.ring.phase = Phase::Fight;
        self.before = [0, 1].map(|i| Place::of(&self.world.fighters[i]));
        self.clock = 0.0;
        self.round += 1;
        self.calls.push(Call::Round(self.round));
    }

    fn tick(&mut self) {
        self.before = [0, 1].map(|i| Place::of(&self.world.fighters[i]));
        let fighting = self.world.ring.phase == Phase::Fight;
        let mut intents = [Intent::default(); 2];
        if fighting {
            for (id, intent) in intents.iter_mut().enumerate() {
                *intent = match &mut self.cpus[id] {
                    Some(cpu) => cpu.decide(&self.world, id),
                    None => self.pending,
                };
            }
        }
        self.world.step(intents);
        let Intent { x, z, dash_held, guard, .. } = self.pending;
        self.pending = Intent { x, z, dash_held, guard, ..Intent::default() };
        let from = self.events.len();
        self.events.extend(self.world.drain());
        for at in from..self.events.len() {
            if let Event { kind: EventKind::Ko { timeout }, fighter } = self.events[at] {
                self.knockout(timeout, fighter);
            }
        }
    }

    fn knockout(&mut self, timeout: bool, beaten: Option<usize>) {
        self.clock = 0.0;
        self.world.ring.slow = if self.demo { 0.0 } else { KO_SLOW };
        if let Some(f) = beaten.map(|id| &mut self.world.fighters[id]) {
            if f.grounded() && !timeout && f.state != State::Launch {
                f.fall();
            }
        }
        self.calls.push(if timeout { Call::Time } else { Call::Ko });
    }

    fn applaud(&mut self) {
        if self.world.ring.phase != Phase::Over || self.clock < APPLAUSE {
            return;
        }
        if let Some(f) = self.world.winner.map(|id| &mut self.world.fighters[id]) {
            if f.state == State::Idle && f.grounded() {
                f.celebrate();
            }
        }
    }
}
