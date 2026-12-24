use crate::paint::{hex, Tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hero {
    Alvor,
    Vespera,
}

#[derive(Debug)]
pub struct Look {
    pub glow: Tone,
    pub rim: Tone,
    pub outline: Tone,
    pub cloth: Tone,
    pub cloth_edge: Tone,
}

const ALVOR: Look = Look { glow: hex(0x5ff5e4), rim: hex(0x9ff6ee), outline: hex(0x10242b), cloth: hex(0x0c4b5a), cloth_edge: hex(0xe6b34a) };
const VESPERA: Look = Look { glow: hex(0xff7a4d), rim: hex(0xffb38a), outline: hex(0x1b0d1e), cloth: hex(0x7d1f2f), cloth_edge: hex(0xf6b27a) };

impl Hero {
    pub const ALL: [Hero; 2] = [Hero::Alvor, Hero::Vespera];

    pub fn look(self) -> &'static Look {
        match self {
            Hero::Alvor => &ALVOR,
            Hero::Vespera => &VESPERA,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Hero::Alvor => "Alvor",
            Hero::Vespera => "Véspera",
        }
    }

    pub fn other(self) -> Hero {
        match self {
            Hero::Alvor => Hero::Vespera,
            Hero::Vespera => Hero::Alvor,
        }
    }
}
