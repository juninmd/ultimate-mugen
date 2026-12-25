#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComboValue {
    pub hits: i32,
    pub damage: f32,
}

impl ComboValue {
    pub fn shown_damage(self) -> i32 {
        self.damage.max(0.0) as i32
    }

    fn beats(self, other: Self) -> bool {
        self.hits > other.hits || (self.hits == other.hits && self.damage > other.damage)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrainingStats {
    pub current: ComboValue,
    pub best: ComboValue,
}

impl TrainingStats {
    pub fn observe(&mut self, hits: i32, damage: f32, live: bool) {
        let damage = if damage.is_finite() {
            damage.max(0.0)
        } else {
            0.0
        };
        let value = ComboValue { hits, damage };
        let combo = hits >= 2;
        self.current = if live && combo {
            value
        } else {
            ComboValue::default()
        };
        if combo && value.beats(self.best) {
            self.best = value;
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_combo_updates_current_and_keeps_the_session_best() {
        let mut stats = TrainingStats::default();
        stats.observe(4, 96.0, true);
        assert_eq!(
            stats.current,
            ComboValue {
                hits: 4,
                damage: 96.0
            }
        );
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 4,
                damage: 96.0
            }
        );
        stats.observe(9, 312.0, true);
        assert_eq!(
            stats.current,
            ComboValue {
                hits: 9,
                damage: 312.0
            }
        );
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 9,
                damage: 312.0
            }
        );
    }

    #[test]
    fn the_current_combo_clears_when_it_ends_but_the_best_stays() {
        let mut stats = TrainingStats::default();
        stats.observe(6, 148.0, true);
        stats.observe(6, 148.0, false);
        assert_eq!(stats.current, ComboValue::default());
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 6,
                damage: 148.0
            }
        );
    }

    #[test]
    fn more_hits_win_and_equal_hits_need_more_damage() {
        let mut stats = TrainingStats::default();
        stats.observe(5, 900.0, false);
        stats.observe(6, 120.0, false);
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 6,
                damage: 120.0
            }
        );
        stats.observe(6, 180.0, false);
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 6,
                damage: 180.0
            }
        );
        stats.observe(6, 120.0, false);
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 6,
                damage: 180.0
            }
        );
        stats.observe(4, 999.0, false);
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 6,
                damage: 180.0
            }
        );
    }

    #[test]
    fn single_hits_and_invalid_damage_do_not_pollute_the_stats() {
        let mut stats = TrainingStats::default();
        stats.observe(1, 50.0, true);
        assert_eq!(stats.current, ComboValue::default());
        assert_eq!(stats.best, ComboValue::default());
        stats.observe(3, f32::NAN, true);
        assert_eq!(
            stats.current,
            ComboValue {
                hits: 3,
                damage: 0.0
            }
        );
        stats.observe(3, -40.0, false);
        assert_eq!(
            stats.best,
            ComboValue {
                hits: 3,
                damage: 0.0
            }
        );
    }

    #[test]
    fn reset_clears_current_and_best() {
        let mut stats = TrainingStats::default();
        stats.observe(8, 250.0, true);
        stats.reset();
        assert_eq!(stats, TrainingStats::default());
    }
}
