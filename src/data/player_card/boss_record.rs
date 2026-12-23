use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct BossBest {
    pub date: String,
    pub boss: String,
    pub squad: u32,
    pub seconds: u32,
}

impl BossBest {
    pub(crate) fn of(&self, date: &str, boss: &str) -> Option<&BossBest> {
        (self.date == date && self.boss == boss && self.squad > 0).then_some(self)
    }

    pub(crate) fn offer(
        &mut self,
        date: &str,
        boss: &str,
        squad: u32,
        seconds: u32,
    ) -> Option<BossBest> {
        let better = match self.of(date, boss) {
            None => true,
            Some(old) => (squad, seconds) < (old.squad, old.seconds),
        };
        if !better || squad == 0 {
            return None;
        }
        *self = BossBest {
            date: date.into(),
            boss: boss.into(),
            squad,
            seconds,
        };
        Some(self.clone())
    }
}

pub(crate) fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::{clock, BossBest};

    #[test]
    fn the_first_win_against_todays_boss_is_the_record() {
        let mut best = BossBest::default();
        assert!(best.of("2026-12-23", "umf:garan").is_none());
        let set = best
            .offer("2026-12-23", "umf:garan", 5, 151)
            .expect("first win sets the record");
        assert_eq!((set.squad, set.seconds), (5, 151));
        assert_eq!(
            best.of("2026-12-23", "umf:garan").map(|b| b.seconds),
            Some(151)
        );
    }

    #[test]
    fn a_smaller_squad_beats_a_faster_time_and_a_tie_needs_a_faster_time() {
        let mut best = BossBest::default();
        best.offer("d", "b", 5, 100);
        assert!(
            best.offer("d", "b", 5, 120).is_none(),
            "slower with the same squad"
        );
        assert!(
            best.offer("d", "b", 10, 40).is_none(),
            "bigger squad never beats a smaller one"
        );
        assert!(best.offer("d", "b", 5, 90).is_some());
        assert!(best.offer("d", "b", 3, 300).is_some());
        assert_eq!((best.squad, best.seconds), (3, 300));
    }

    #[test]
    fn a_new_day_or_a_new_boss_starts_over() {
        let mut best = BossBest::default();
        best.offer("d1", "b", 1, 30);
        assert!(best.of("d2", "b").is_none());
        assert!(best.offer("d2", "b", 20, 900).is_some());
        assert!(best.offer("d2", "other", 20, 999).is_some());
        assert!(best.of("d2", "b").is_none());
    }

    #[test]
    fn the_clock_reads_minutes_and_seconds() {
        assert_eq!(clock(151), "2:31");
        assert_eq!(clock(9), "0:09");
    }
}
