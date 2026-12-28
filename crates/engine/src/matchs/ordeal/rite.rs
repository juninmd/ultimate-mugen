use super::*;

const TEMPEST_SHARE: f32 = 0.04;
const CALDERA_SHARE: f32 = 0.03;
const CALDERA_TILES: f32 = 3.0;
const WAVE: Nature = Nature {
    warn: 56,
    ticks: 140,
    bite: 140,
    half: 28.0,
};
const LIGHTNING: Nature = Nature {
    warn: 38,
    ticks: 14,
    bite: 4,
    half: 40.0,
};
const GEYSER: Nature = Nature {
    warn: 84,
    ticks: 54,
    bite: 30,
    half: 58.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    pub warn: i32,
    pub ticks: i32,
    pub bite: i32,
    pub half: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rite {
    Tempest,
    Caldera,
}

impl Rite {
    pub fn half(self) -> f32 {
        match self {
            Rite::Tempest => ORDEAL_HALF,
            Rite::Caldera => super::super::ARENA_HALF_WIDTH * CALDERA_TILES,
        }
    }

    pub(super) fn spot(self, x: f32) -> f32 {
        match self {
            Rite::Tempest => x,
            Rite::Caldera => {
                let last = self.half() - VENT_STEP;
                (x.clamp(-last, last) / VENT_STEP).round() * VENT_STEP
            }
        }
    }

    pub(super) fn nature(self, kind: PerilKind) -> Nature {
        match (self, kind) {
            (_, PerilKind::Ray | PerilKind::Blade) => WAVE,
            (Rite::Tempest, PerilKind::Bolt) => LIGHTNING,
            (Rite::Caldera, PerilKind::Bolt) => GEYSER,
        }
    }

    pub(super) fn blow_share(self) -> f32 {
        match self {
            Rite::Tempest => TEMPEST_SHARE,
            Rite::Caldera => CALDERA_SHARE,
        }
    }
}

impl Ordeal {
    pub(super) fn feels(&self, physical: bool) -> bool {
        match self.rite {
            Rite::Tempest => physical,
            Rite::Caldera => self.crack > 0,
        }
    }

    pub(super) fn count_blow(&mut self) {
        self.unpaid += 1;
        if self.rite == Rite::Tempest {
            self.taken += 1;
            if self.taken == STORM_HITS {
                self.recoil = globe::RECOIL_TICKS;
            }
        }
    }
}
