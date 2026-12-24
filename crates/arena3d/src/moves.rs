use crate::clip::Clip;

pub const ARENA_RADIUS: f32 = 13.4;
pub const PILLAR_RADIUS: f32 = 0.72;
pub const FIGHTER_RADIUS: f32 = 0.42;
pub const FIGHTER_HEIGHT: f32 = 1.75;
pub const WAVE_COST: f32 = 20.0;
pub const PURSUIT_COST: f32 = 25.0;
pub const SPECIAL_COST: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveId {
    Light1,
    Light2,
    Light3,
    Heavy,
    AirLight,
    AirLight2,
    AirHeavy,
    Rush,
    Wave,
    Special,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    Wave,
    Special,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub damage: f32,
    pub stun: f32,
    pub push: f32,
    pub knock: f32,
    pub lift: Option<f32>,
    pub stop: f32,
    pub energy: f32,
    pub guard: f32,
}

pub const HIT: Hit = Hit { damage: 0.0, stun: 0.4, push: 3.0, knock: 0.0, lift: None, stop: 0.05, energy: 0.0, guard: 11.0 };

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub clip: Clip,
    pub speed: f32,
    pub from: f32,
    pub end: f32,
    pub active: &'static [[f32; 2]],
    pub reach: f32,
    pub arc: f32,
    pub hit: Hit,
    pub finisher: Option<Hit>,
    pub next: Option<(MoveId, f32)>,
    pub recover: Option<(Clip, f32)>,
    pub chase: f32,
    pub charge: f32,
    pub shot: Option<(ShotKind, f32)>,
    pub dive: f32,
    pub jump_cancel: bool,
    pub hover: bool,
    pub through: bool,
}

const MOVE: Move = Move {
    clip: Clip::SlashA, speed: 1.0, from: 0.0, end: 1.0, active: &[], reach: 0.0, arc: 0.0, hit: HIT, finisher: None, next: None,
    recover: None, chase: 0.0, charge: 0.0, shot: None, dive: 0.0, jump_cancel: false, hover: false, through: false,
};

const LIGHT1: Move = Move {
    clip: Clip::SlashA, speed: 1.3, from: 0.06, end: 0.43, active: &[[0.14, 0.3]], reach: 2.1, arc: 2.6, chase: 9.0,
    hit: Hit { damage: 42.0, stun: 0.42, push: 2.4, stop: 0.05, energy: 7.0, ..HIT },
    next: Some((MoveId::Light2, 0.3)), recover: Some((Clip::RestA, 0.24)), ..MOVE
};
const LIGHT2: Move = Move {
    clip: Clip::SlashB, speed: 1.3, from: 0.06, end: 0.5, active: &[[0.18, 0.32]], reach: 2.2, arc: 2.8, chase: 9.0,
    hit: Hit { damage: 46.0, stun: 0.45, push: 2.6, stop: 0.06, energy: 7.0, ..HIT },
    next: Some((MoveId::Light3, 0.33)), recover: Some((Clip::RestB, 0.26)), ..MOVE
};
const LIGHT3: Move = Move {
    clip: Clip::SlashC, speed: 1.35, from: 0.0, end: 1.15, active: &[[0.06, 0.26], [0.62, 0.78]], reach: 2.4, arc: 3.4, chase: 8.0,
    hit: Hit { damage: 40.0, stun: 0.62, push: 1.6, stop: 0.07, energy: 7.0, ..HIT },
    finisher: Some(Hit { damage: 72.0, stun: 0.62, push: 1.6, knock: 9.5, lift: Some(4.6), stop: 0.12, energy: 7.0, ..HIT }), ..MOVE
};
const HEAVY: Move = Move {
    clip: Clip::Cleave, speed: 1.35, from: 0.02, end: 1.02, active: &[[0.4, 0.54]], reach: 2.35, arc: 2.4, chase: 7.0, jump_cancel: true,
    hit: Hit { damage: 88.0, stun: 0.5, knock: 1.6, lift: Some(9.4), stop: 0.12, energy: 12.0, guard: 46.0, ..HIT }, ..MOVE
};
const AIR_LIGHT: Move = Move {
    clip: Clip::SlashB, speed: 1.45, from: 0.1, end: 0.46, active: &[[0.18, 0.34]], reach: 2.3, arc: 3.4, chase: 9.0, hover: true,
    hit: Hit { damage: 38.0, stun: 0.4, knock: 1.4, lift: Some(4.2), stop: 0.05, energy: 6.0, ..HIT },
    next: Some((MoveId::AirLight2, 0.32)), ..MOVE
};
const AIR_LIGHT2: Move = Move {
    clip: Clip::SlashA, speed: 1.35, from: 0.08, end: 0.42, active: &[[0.14, 0.3]], reach: 2.3, arc: 3.4, chase: 9.0, hover: true,
    hit: Hit { damage: 40.0, stun: 0.4, knock: 1.4, lift: Some(4.4), stop: 0.05, energy: 6.0, ..HIT }, ..MOVE
};
const AIR_HEAVY: Move = Move {
    clip: Clip::Cleave, speed: 1.5, from: 0.2, end: 0.86, active: &[[0.38, 0.6]], reach: 2.4, arc: 3.0, dive: 13.0,
    hit: Hit { damage: 82.0, stun: 0.5, knock: 6.5, lift: Some(-13.0), stop: 0.12, energy: 10.0, guard: 34.0, ..HIT }, ..MOVE
};
const RUSH: Move = Move {
    clip: Clip::Rush, speed: 1.25, from: 0.08, end: 0.95, active: &[[0.2, 0.46]], reach: 1.9, arc: 4.0, through: true,
    hit: Hit { damage: 74.0, stun: 0.55, knock: 5.5, lift: Some(4.4), stop: 0.1, energy: 10.0, guard: 26.0, ..HIT }, ..MOVE
};
const WAVE: Move = Move {
    clip: Clip::SlashA, speed: 1.05, from: 0.04, end: 0.43, shot: Some((ShotKind::Wave, 0.26)), recover: Some((Clip::RestA, 0.2)), ..MOVE
};
const SPECIAL: Move = Move {
    clip: Clip::Cleave, speed: 0.95, from: 0.12, end: 1.1, shot: Some((ShotKind::Special, 0.44)), charge: 0.95, ..MOVE
};

impl MoveId {
    pub fn spec(self) -> &'static Move {
        match self {
            MoveId::Light1 => &LIGHT1,
            MoveId::Light2 => &LIGHT2,
            MoveId::Light3 => &LIGHT3,
            MoveId::Heavy => &HEAVY,
            MoveId::AirLight => &AIR_LIGHT,
            MoveId::AirLight2 => &AIR_LIGHT2,
            MoveId::AirHeavy => &AIR_HEAVY,
            MoveId::Rush => &RUSH,
            MoveId::Wave => &WAVE,
            MoveId::Special => &SPECIAL,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShotSpec {
    pub speed: f32,
    pub life: f32,
    pub radius: f32,
    pub height: f32,
    pub homing: f32,
    pub pillar: i32,
    pub hit: Hit,
}

const WAVE_SHOT: ShotSpec = ShotSpec {
    speed: 15.0, life: 1.5, radius: 0.75, height: 1.6, homing: 0.85, pillar: 1,
    hit: Hit { damage: 56.0, stun: 0.45, push: 5.0, energy: 3.0, stop: 0.06, guard: 14.0, ..HIT },
};
const SPECIAL_SHOT: ShotSpec = ShotSpec {
    speed: 21.0, life: 1.5, radius: 1.9, height: 4.2, homing: 0.35, pillar: 9,
    hit: Hit { damage: 250.0, stun: 0.7, knock: 13.0, lift: Some(8.0), stop: 0.22, guard: 60.0, ..HIT },
};

impl ShotKind {
    pub fn spec(self) -> &'static ShotSpec {
        match self {
            ShotKind::Wave => &WAVE_SHOT,
            ShotKind::Special => &SPECIAL_SHOT,
        }
    }
}
