use crate::i18n::tr3;
use serde::{Deserialize, Serialize};

#[path = "league/store.rs"]
pub mod store;

pub const THRESHOLDS: [u32; 6] = [0, 400, 900, 1600, 2500, 3600];
pub const WIN_LP: i32 = 28;
pub const PERFECT_BONUS: i32 = 6;
pub const STREAK_BONUS: i32 = 8;
pub const STREAK_AT: u32 = 3;
pub const LOSS_LP: u32 = 20;
pub const SERIES_NEED: u8 = 2;
pub const SERIES_FAIL_DROP: u32 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
    Platinum,
    Diamond,
    Master,
}

impl Tier {
    pub const ALL: [Tier; 6] = [
        Tier::Bronze,
        Tier::Silver,
        Tier::Gold,
        Tier::Platinum,
        Tier::Diamond,
        Tier::Master,
    ];

    pub fn index(self) -> usize {
        match self {
            Tier::Bronze => 0,
            Tier::Silver => 1,
            Tier::Gold => 2,
            Tier::Platinum => 3,
            Tier::Diamond => 4,
            Tier::Master => 5,
        }
    }

    pub fn threshold(self) -> u32 {
        THRESHOLDS[self.index()]
    }

    pub fn next(self) -> Option<Tier> {
        Self::ALL.get(self.index() + 1).copied()
    }

    pub fn ai_level(self) -> i32 {
        [4, 5, 6, 7, 8, 8][self.index()]
    }

    pub fn label(self) -> &'static str {
        match self {
            Tier::Bronze => tr3("BRONZE", "BRONZE", "BRONCE"),
            Tier::Silver => tr3("PRATA", "SILVER", "PLATA"),
            Tier::Gold => tr3("OURO", "GOLD", "ORO"),
            Tier::Platinum => tr3("PLATINA", "PLATINUM", "PLATINO"),
            Tier::Diamond => tr3("DIAMANTE", "DIAMOND", "DIAMANTE"),
            Tier::Master => tr3("MESTRE", "MASTER", "MAESTRO"),
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            Tier::Bronze => [0.80, 0.48, 0.28],
            Tier::Silver => [0.76, 0.82, 0.90],
            Tier::Gold => [1.0, 0.80, 0.25],
            Tier::Platinum => [0.45, 0.90, 0.86],
            Tier::Diamond => [0.48, 0.72, 1.0],
            Tier::Master => [0.95, 0.35, 0.55],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Series {
    pub wins: u8,
    pub losses: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LeagueState {
    pub lp: u32,
    pub wins: u32,
    pub losses: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub matches: u32,
    pub series: Option<Series>,
    pub opponent: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub won: bool,
    pub perfect: bool,
    pub lp_delta: i32,
    pub series_started: bool,
    pub promoted: Option<Tier>,
    pub series_failed: bool,
    pub floor_protected: bool,
    pub streak: u32,
}

impl LeagueState {
    pub fn tier(&self) -> Tier {
        Tier::ALL
            .iter()
            .rev()
            .copied()
            .find(|tier| self.lp >= tier.threshold())
            .unwrap_or(Tier::Bronze)
    }

    pub fn series_target(&self) -> Option<Tier> {
        self.series.and_then(|_| self.tier().next())
    }

    pub fn progress(&self) -> f32 {
        let tier = self.tier();
        let Some(next) = tier.next() else {
            return 1.0;
        };
        let span = next.threshold().saturating_sub(tier.threshold()).max(1);
        ((self.lp.saturating_sub(tier.threshold())) as f32 / span as f32).clamp(0.0, 1.0)
    }

    pub fn at_floor(&self) -> bool {
        self.lp <= self.tier().threshold()
    }

    pub fn win_reward(&self) -> i32 {
        WIN_LP
            + if self.streak + 1 >= STREAK_AT {
                STREAK_BONUS
            } else {
                0
            }
    }

    pub fn apply(&mut self, won: bool, perfect: bool) -> Report {
        let mut r = Report {
            won,
            perfect,
            ..Default::default()
        };
        self.matches = self.matches.saturating_add(1);
        let before = self.lp;
        let tier = self.tier();
        if won {
            self.wins = self.wins.saturating_add(1);
            self.streak = self.streak.saturating_add(1);
            self.best_streak = self.best_streak.max(self.streak);
        } else {
            self.losses = self.losses.saturating_add(1);
            self.streak = 0;
        }
        if let Some(mut series) = self.series {
            if won {
                series.wins = series.wins.saturating_add(1);
            } else {
                series.losses = series.losses.saturating_add(1);
            }
            if series.wins >= SERIES_NEED {
                if let Some(target) = self.tier().next() {
                    self.lp = target.threshold();
                    self.series = None;
                    r.promoted = Some(target);
                }
            } else if series.losses >= SERIES_NEED {
                let floor = self.tier().threshold();
                let target = self.tier().next().map_or(floor, Tier::threshold);
                self.lp = target.saturating_sub(SERIES_FAIL_DROP).max(floor);
                self.series = None;
                r.series_failed = true;
            } else {
                self.series = Some(series);
            }
            r.lp_delta = self.lp as i32 - before as i32;
            r.streak = self.streak;
            return r;
        }
        if won {
            let gain = WIN_LP
                + if perfect { PERFECT_BONUS } else { 0 }
                + if self.streak >= STREAK_AT {
                    STREAK_BONUS
                } else {
                    0
                };
            self.lp = self.lp.saturating_add(gain as u32);
            if let Some(target) = tier.next() {
                if self.lp >= target.threshold() {
                    self.lp = target.threshold().saturating_sub(1);
                    self.series = Some(Series::default());
                    r.series_started = true;
                }
            }
        } else {
            let floor = tier.threshold();
            let want = self.lp.saturating_sub(LOSS_LP);
            let after = want.max(floor);
            r.floor_protected = after == before || before.saturating_sub(after) < LOSS_LP;
            self.lp = after;
        }
        r.lp_delta = self.lp as i32 - before as i32;
        r.streak = self.streak;
        r
    }
}

pub fn pool_slot(base: u32, offset: u32, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        ((base as usize).wrapping_add(offset as usize)) % len
    }
}

#[cfg(test)]
#[path = "league_tests.rs"]
mod tests;
