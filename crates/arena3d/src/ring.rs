use crate::event::{Event, EventKind};
use crate::fighter::Fighter;
use crate::moves::ShotKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Fight,
    Over,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub id: u32,
    pub kind: ShotKind,
    pub owner: usize,
    pub at: [f32; 3],
    pub angle: f32,
    pub life: f32,
    pub spent: bool,
}

pub struct Ring {
    pub phase: Phase,
    pub training: bool,
    pub freeze: f32,
    pub slow: f32,
    pub shots: Vec<Shot>,
    pub(crate) events: Vec<Event>,
    pub(crate) beaten: Option<usize>,
    pub(crate) head_hit: bool,
    pub(crate) serial: u32,
}

impl Ring {
    pub(crate) fn new() -> Ring {
        Ring { phase: Phase::Ready, training: false, freeze: 0.0, slow: 0.0, shots: Vec::new(), events: Vec::new(), beaten: None, head_hit: false, serial: 0 }
    }

    pub(crate) fn emit(&mut self, kind: EventKind, fighter: usize) {
        self.events.push(Event { kind, fighter: Some(fighter) });
    }

    pub(crate) fn emit_arena(&mut self, kind: EventKind) {
        self.events.push(Event { kind, fighter: None });
    }

    pub(crate) fn hurt(&mut self, f: &mut Fighter, damage: f32) {
        if self.phase != Phase::Fight {
            return;
        }
        let floor = if self.training { 1.0 } else { 0.0 };
        f.hp = (f.hp - damage).max(floor);
        if f.hp <= 0.0 {
            self.phase = Phase::Over;
            self.beaten = Some(f.id);
            self.emit(EventKind::Ko { timeout: false }, f.id);
        }
    }
}
