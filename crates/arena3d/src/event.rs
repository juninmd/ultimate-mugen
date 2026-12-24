use crate::moves::{MoveId, ShotKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventKind {
    Restart,
    Attack(MoveId),
    Hit { target: usize, at: [f32; 3], damage: f32, behind: bool, power: f32, angle: f32 },
    Block { at: [f32; 3] },
    Parry { at: [f32; 3] },
    Crush { at: [f32; 3] },
    Perfect,
    Dodge,
    Vanish,
    Appear,
    Jump,
    Land,
    Ground { power: f32 },
    Slam,
    Wall,
    Chip { pillar: usize },
    Break { pillar: usize },
    Charge,
    Shoot(ShotKind),
    Fizzle { kind: ShotKind, at: [f32; 3] },
    Denied,
    Ko { timeout: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub kind: EventKind,
    pub fighter: Option<usize>,
}
