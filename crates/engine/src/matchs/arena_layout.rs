use super::power_arena::ARENA_HALF_WIDTH;
use super::power_platforms::{ARENA_PERIOD_TILES, ARENA_PLATFORMS, ARENA_ROOF_Y, FIRST_TIER};
use super::Match;

pub type ArenaPlatform = (f32, f32, f32);

pub const BOSS_ARENA_HALF_WIDTH: f32 = ARENA_HALF_WIDTH * super::BOSS_MIN_TILES as f32;
const BOSS_FIRST_TIER: f32 = -52.0;
const BOSS_ROOF_Y: f32 = -208.0;

#[derive(Debug, PartialEq)]
pub struct ArenaLayout {
    pub half_period: f32,
    pub first_tier: f32,
    pub roof: f32,
    pub platforms: &'static [ArenaPlatform],
}

static POWER_ARENA: ArenaLayout = ArenaLayout {
    half_period: ARENA_HALF_WIDTH * ARENA_PERIOD_TILES as f32,
    first_tier: FIRST_TIER,
    roof: ARENA_ROOF_Y,
    platforms: &ARENA_PLATFORMS,
};

static BOSS_ARENA: ArenaLayout = ArenaLayout {
    half_period: BOSS_ARENA_HALF_WIDTH,
    first_tier: BOSS_FIRST_TIER,
    roof: BOSS_ROOF_Y,
    platforms: &[
        (-2560.0, -2320.0, BOSS_FIRST_TIER),
        (-2000.0, -1760.0, BOSS_FIRST_TIER),
        (-1440.0, -1120.0, BOSS_FIRST_TIER),
        (-800.0, -560.0, BOSS_FIRST_TIER),
        (-320.0, -80.0, BOSS_FIRST_TIER),
        (80.0, 320.0, BOSS_FIRST_TIER),
        (560.0, 800.0, BOSS_FIRST_TIER),
        (1120.0, 1440.0, BOSS_FIRST_TIER),
        (1760.0, 2000.0, BOSS_FIRST_TIER),
        (2320.0, 2560.0, BOSS_FIRST_TIER),
        (-2280.0, -2040.0, -104.0),
        (-1720.0, -1480.0, -104.0),
        (-1080.0, -840.0, -104.0),
        (-520.0, -360.0, -104.0),
        (-120.0, 120.0, -104.0),
        (360.0, 520.0, -104.0),
        (840.0, 1080.0, -104.0),
        (1480.0, 1720.0, -104.0),
        (2040.0, 2280.0, -104.0),
        (-2000.0, -1840.0, -156.0),
        (-1440.0, -1200.0, -156.0),
        (-800.0, -560.0, -156.0),
        (-320.0, -160.0, -156.0),
        (160.0, 320.0, -156.0),
        (560.0, 800.0, -156.0),
        (1200.0, 1440.0, -156.0),
        (1840.0, 2000.0, -156.0),
        (-1160.0, -920.0, BOSS_ROOF_Y),
        (920.0, 1160.0, BOSS_ROOF_Y),
    ],
};

static ORDEAL_ARENA: ArenaLayout = ArenaLayout {
    half_period: super::ORDEAL_HALF,
    first_tier: BOSS_FIRST_TIER,
    roof: BOSS_FIRST_TIER * 2.0,
    platforms: &[],
};

pub(super) fn of(boss_fight: bool, ordeal: bool) -> &'static ArenaLayout {
    if ordeal {
        &ORDEAL_ARENA
    } else if boss_fight {
        &BOSS_ARENA
    } else {
        &POWER_ARENA
    }
}

impl ArenaLayout {
    pub fn local(&self, x: f32) -> f32 {
        (x + self.half_period).rem_euclid(self.half_period * 2.0) - self.half_period
    }

    pub(super) fn floor_below(&self, x: f32, previous_y: f32) -> f32 {
        let local = self.local(x);
        self.platforms
            .iter()
            .filter(|&&(left, right, top)| local >= left && local <= right && previous_y <= top)
            .map(|&(_, _, top)| top)
            .min_by(f32::total_cmp)
            .unwrap_or(0.0)
    }

    pub(crate) fn under_first_tier(&self, local: f32) -> bool {
        self.first_tier_platforms()
            .any(|&(left, right, _)| local >= left && local <= right)
    }

    pub(crate) fn nearest_first_tier_center(&self, local: f32) -> f32 {
        self.first_tier_platforms()
            .map(|(left, right, _)| (left + right) * 0.5)
            .min_by(|a, b| (*a - local).abs().total_cmp(&(*b - local).abs()))
            .unwrap_or(0.0)
    }

    fn first_tier_platforms(&self) -> impl Iterator<Item = &'static ArenaPlatform> + '_ {
        self.platforms
            .iter()
            .filter(|platform| platform.2 == self.first_tier)
    }
}

impl Match {
    pub fn arena_layout(&self) -> &'static ArenaLayout {
        of(self.boss.is_some(), self.ordeal.is_some())
    }
}
