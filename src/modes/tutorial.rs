use ume_engine::input::k;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Move,
    Block,
    Attack,
    Special,
    Charge,
    Transform,
    Super,
}

pub const LESSONS: [Lesson; 7] = [
    Lesson::Move,
    Lesson::Block,
    Lesson::Attack,
    Lesson::Special,
    Lesson::Charge,
    Lesson::Transform,
    Lesson::Super,
];

impl Lesson {
    pub fn hold_frames(self) -> f32 {
        match self {
            Lesson::Move => 20.0,
            Lesson::Block => 30.0,
            Lesson::Charge => 45.0,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    pub bits: u32,
    pub facing: f32,
    pub form: u8,
    pub power: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Tracker {
    pub lesson: usize,
    pub held: f32,
    pub flash: f32,
    prev: u32,
    prev_power: f32,
    base_form: u8,
    started: bool,
}

impl Tracker {
    pub fn new() -> Self {
        Tracker::default()
    }

    pub fn current(&self) -> Option<Lesson> {
        LESSONS.get(self.lesson).copied()
    }

    pub fn done(&self) -> bool {
        self.lesson >= LESSONS.len()
    }

    pub fn progress(&self) -> f32 {
        match self.current() {
            Some(lesson) if lesson.hold_frames() > 0.0 => {
                (self.held / lesson.hold_frames()).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.flash = (self.flash - dt).max(0.0);
    }

    pub fn observe(&mut self, sample: Sample, dt_frames: f32) -> bool {
        let fresh = sample.bits & !self.prev;
        let power_spent = self.prev_power - sample.power;
        self.prev = sample.bits;
        self.prev_power = sample.power;
        let Some(lesson) = self.current() else {
            return false;
        };
        if !self.started {
            self.started = true;
            self.base_form = sample.form;
        }
        let back = if sample.facing >= 0.0 { k::L } else { k::R };
        let holding = match lesson {
            Lesson::Move => sample.bits & (k::L | k::R) != 0,
            Lesson::Block => sample.bits & (back | k::GUARD) != 0,
            Lesson::Charge => sample.bits & k::S != 0,
            _ => false,
        };
        self.held = if holding {
            self.held + dt_frames.max(0.0)
        } else {
            0.0
        };
        let clear = match lesson {
            Lesson::Move | Lesson::Block | Lesson::Charge => self.held >= lesson.hold_frames(),
            Lesson::Attack => fresh & (k::X | k::Y | k::Z | k::A | k::B | k::C) != 0,
            Lesson::Special => {
                fresh & (k::D2 | k::E) != 0 || (fresh & k::W != 0 && sample.bits & k::D2 == 0)
            }
            Lesson::Transform => {
                sample.form > self.base_form || (fresh & k::T != 0 && sample.form > 0)
            }
            Lesson::Super => {
                (fresh & k::W != 0 && sample.bits & k::D2 != 0)
                    || (fresh & k::D2 != 0 && sample.bits & k::W != 0)
                    || power_spent >= 900.0
            }
        };
        if !clear {
            return false;
        }
        self.lesson += 1;
        self.held = 0.0;
        self.started = false;
        self.flash = 1.6;
        true
    }
}

pub fn notation(bits: u32) -> String {
    let dx = (bits & k::R != 0) as i32 - (bits & k::L != 0) as i32;
    let dy = (bits & k::D != 0) as i32 - (bits & k::U != 0) as i32;
    let arrow = match (dx, dy) {
        (-1, -1) => "↖",
        (0, -1) => "↑",
        (1, -1) => "↗",
        (-1, 0) => "←",
        (1, 0) => "→",
        (-1, 1) => "↙",
        (0, 1) => "↓",
        (1, 1) => "↘",
        _ => "·",
    };
    let names = [
        (k::X, "LP"),
        (k::Y, "HP"),
        (k::Z, "MP"),
        (k::A, "LK"),
        (k::B, "HK"),
        (k::C, "MK"),
        (k::D2, "SP1"),
        (k::W, "SP2"),
        (k::E, "SP3"),
        (k::T, "AWAKE"),
        (k::S, "CHG"),
        (k::GUARD, "GRD"),
        (k::TAUNT, "TAUNT"),
    ];
    let buttons: Vec<&str> = names
        .iter()
        .filter(|(bit, _)| bits & bit != 0)
        .map(|(_, name)| *name)
        .collect();
    if buttons.is_empty() {
        arrow.to_string()
    } else {
        format!("{arrow} {}", buttons.join("+"))
    }
}

#[cfg(test)]
mod tests;
