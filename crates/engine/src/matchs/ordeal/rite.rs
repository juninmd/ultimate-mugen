use super::*;

const TEMPEST_SHARE: f32 = 0.04;
const CRACKED_SHARE: f32 = 0.03;
const CRATER_TILES: f32 = 3.0;
const WAVE: Nature = Nature {
    warn: 56,
    ticks: 140,
    bite: 140,
    half: 28.0,
    sweep: 6.5,
};
const LIGHTNING: Nature = Nature {
    warn: 38,
    ticks: 14,
    bite: 4,
    half: 40.0,
    sweep: 0.0,
};
const GEYSER: Nature = Nature {
    warn: 84,
    ticks: 54,
    bite: 30,
    half: 58.0,
    sweep: 0.0,
};
const KRAKEN: Nature = Nature {
    warn: 54,
    ticks: 46,
    bite: 10,
    half: 44.0,
    sweep: 0.0,
};
const LASER: Nature = Nature {
    warn: 64,
    ticks: 110,
    bite: 110,
    half: 30.0,
    sweep: 2.4,
};
const ICICLE: Nature = Nature {
    warn: 50,
    ticks: 30,
    bite: 6,
    half: 38.0,
    sweep: 0.0,
};
const CLAW: Nature = Nature {
    warn: 52,
    ticks: 40,
    bite: 12,
    half: 42.0,
    sweep: 0.0,
};
const LOTUS: Nature = Nature {
    warn: 54,
    ticks: 42,
    bite: 12,
    half: 46.0,
    sweep: 0.0,
};
const SKY_CUT: Nature = Nature {
    warn: 50,
    ticks: 22,
    bite: 6,
    half: 40.0,
    sweep: 0.0,
};
const PETAL_SWORD: Nature = Nature {
    warn: 52,
    ticks: 34,
    bite: 8,
    half: 40.0,
    sweep: 0.0,
};

const DECREE: Nature = Nature {
    warn: 70,
    ticks: 34,
    bite: 8,
    half: 52.0,
    sweep: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    pub warn: i32,
    pub ticks: i32,
    pub bite: i32,
    pub half: f32,
    pub sweep: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rite {
    Tempest,
    Caldera,
    Deck,
    Throne,
    Whiteout,
    Moonless,
    Mirage,
    Toll,
    Bloom,
    Court,
}

impl Rite {
    pub fn half(self) -> f32 {
        match self {
            Rite::Tempest => ORDEAL_HALF,
            _ => super::super::ARENA_HALF_WIDTH * CRATER_TILES,
        }
    }

    pub(super) fn spot(self, x: f32) -> f32 {
        match self {
            Rite::Caldera => {
                let last = self.half() - VENT_STEP;
                (x.clamp(-last, last) / VENT_STEP).round() * VENT_STEP
            }
            _ => x,
        }
    }

    pub(super) fn nature(self, kind: PerilKind) -> Nature {
        match (self, kind) {
            (_, PerilKind::Ray | PerilKind::Blade) => WAVE,
            (Rite::Tempest, PerilKind::Bolt) => LIGHTNING,
            (Rite::Caldera, PerilKind::Bolt) => GEYSER,
            (Rite::Deck, PerilKind::Bolt) => KRAKEN,
            (Rite::Throne, PerilKind::Bolt) => LASER,
            (Rite::Whiteout, PerilKind::Bolt) => ICICLE,
            (Rite::Moonless, PerilKind::Bolt) => CLAW,
            (Rite::Mirage, PerilKind::Bolt) => LOTUS,
            (Rite::Toll, PerilKind::Bolt) => SKY_CUT,
            (Rite::Bloom, PerilKind::Bolt) => PETAL_SWORD,
            (Rite::Court, PerilKind::Bolt) => DECREE,
        }
    }

    pub(super) fn blow_share(self) -> f32 {
        match self {
            Rite::Tempest => TEMPEST_SHARE,
            _ => CRACKED_SHARE,
        }
    }
}

impl Ordeal {
    pub(super) fn feels(&self, physical: bool) -> bool {
        match self.rite {
            Rite::Tempest => physical,
            Rite::Moonless => self.crack > 0 || self.moon.bared,
            _ => self.crack > 0,
        }
    }

    pub(super) fn count_blow(&mut self) {
        self.unpaid += 1;
        let share = match self.rite {
            Rite::Tempest => STORM_HITS,
            Rite::Moonless if self.crack == 0 => MOON_HITS,
            _ => return,
        };
        self.taken += 1;
        if self.taken == share {
            self.recoil = globe::RECOIL_TICKS;
        }
    }
}
