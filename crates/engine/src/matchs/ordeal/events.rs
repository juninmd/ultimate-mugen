use super::PerilKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OrdealEvent {
    Immune {
        fighter: u32,
        x: f32,
        y: f32,
    },
    Opened {
        fighter: u32,
        x: f32,
    },
    Globe {
        fighter: u32,
        x: f32,
    },
    Warned {
        kind: PerilKind,
        x: f32,
    },
    Loosed {
        kind: PerilKind,
        x: f32,
    },
    Lit {
        x: f32,
    },
    Fired {
        x: f32,
        dir: f32,
    },
    Chipped {
        x: f32,
        left: i32,
    },
    Raised,
    Doused {
        x: f32,
    },
    Kindled {
        fighter: u32,
        x: f32,
    },
    Frozen {
        fighter: u32,
        x: f32,
    },
    Bared {
        fighter: u32,
        x: f32,
    },
    Dealt {
        x: f32,
    },
    Popped {
        x: f32,
    },
    Rung {
        x: f32,
    },
    Cut {
        x: f32,
    },
    Parried {
        fighter: u32,
        x: f32,
    },
    Slashed {
        fighter: u32,
        x: f32,
        braced: bool,
    },
    Shaken {
        x: f32,
    },
    Flayed {
        fighter: u32,
        x: f32,
    },
    Sent {
        wave: u8,
    },
    Felled {
        x: f32,
        left: u32,
    },
    Loosened {
        x: f32,
    },
    Crashed {
        x: f32,
    },
    Struck {
        kind: PerilKind,
        fighter: u32,
        x: f32,
    },
}
