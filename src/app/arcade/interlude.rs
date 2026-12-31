use crate::app::cutscene::fate;
use crate::app::cutscene::interlude::{AFTER, DAWN, EVE, NIGHTMARE, RISE, WATCH};
use crate::app::cutscene::possession::{CHALLENGER, FREED, POSSESSION, TOGETHER};
use crate::app::{App, Mode, Screen};

const FEWEST_RIVALS: usize = 3;

pub(super) fn due(rivals: usize, wins: usize, told: u8) -> Option<u8> {
    if rivals < FEWEST_RIVALS || wins == 0 || wins >= rivals {
        return None;
    }
    let next = if wins + 1 == rivals {
        EVE
    } else if wins >= rivals / 2 {
        NIGHTMARE
    } else if wins >= rivals / 4 {
        WATCH
    } else {
        return None;
    };
    (next > told).then_some(next)
}

impl App {
    pub(crate) fn tells_an_interlude(&mut self, wins: usize) -> bool {
        let Some(kind) = self.arcade_interlude(wins) else {
            return false;
        };
        if let Some(run) = self.arcade.as_mut() {
            run.told = kind;
        }
        self.screen = Screen::Cutscene {
            kind,
            page: 0,
            t: 0.0,
        };
        true
    }

    fn arcade_interlude(&self, wins: usize) -> Option<u8> {
        let run = self
            .arcade
            .as_ref()
            .filter(|run| self.mode == Mode::Arcade && !run.routed())?;
        let boss = self.boss_idx()?;
        let rivals = run.ladder.iter().position(|&rung| rung == boss)?;
        due(rivals, wins, run.told)
    }

    pub(crate) fn rival_waits(&self) -> bool {
        self.arcade
            .as_ref()
            .is_some_and(|run| self.story_rival_cue(run.index))
    }

    pub(crate) fn beaten_rival(&self) -> Option<usize> {
        let run = self.arcade.as_ref()?;
        run.ladder.get(run.index.checked_sub(1)?).copied()
    }

    pub(crate) fn next_boss(&self) -> Option<usize> {
        let next = self
            .boss_progression
            .current_boss_id(&self.player_char_id());
        let beaten = self.boss_idx();
        (0..self.reg.chars.len())
            .find(|&i| {
                crate::boss::clean_id(&self.reg.chars[i].id) == next
                    && !self.reg.chars[i].broken.get()
            })
            .filter(|&i| Some(i) != beaten)
    }

    pub(crate) fn scene_boss(&self, kind: u8) -> Option<usize> {
        match kind {
            0 | WATCH | NIGHTMARE | DAWN | EVE | CHALLENGER => self.boss_idx(),
            AFTER => self.next_boss(),
            kind if fate::foretold(kind) => self.boss_idx(),
            kind if super::boss_intro::is(kind) => self.boss_idx().or(Some(self.sel.1)),
            _ => Some(self.sel.1),
        }
    }

    pub(crate) fn scene_guests(&self, kind: u8) -> [Option<usize>; 2] {
        match kind {
            WATCH | EVE => [self.beaten_rival(), None],
            NIGHTMARE | DAWN | POSSESSION => [None, Some(self.sel.0)],
            CHALLENGER | TOGETHER => [None, self.puppet()],
            FREED => [self.champion(), None],
            kind if fate::is(kind) => self.fate_guests(kind),
            _ => [None, None],
        }
    }

    pub(crate) fn rises_again(&mut self, winner: usize) -> bool {
        if winner != 1 || self.arcade_boss_phase() == 0 {
            return false;
        }
        let Some(run) = self.arcade.as_mut().filter(|run| !run.rose) else {
            return false;
        };
        run.rose = true;
        self.session = None;
        self.screen = Screen::Cutscene {
            kind: RISE,
            page: 0,
            t: 0.0,
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn climb(rivals: usize, skipped: Option<usize>) -> Vec<Option<u8>> {
        let mut told = 0;
        (0..=rivals)
            .map(|wins| {
                let kind = due(rivals, wins, told).filter(|_| Some(wins) != skipped);
                told = kind.unwrap_or(told);
                kind
            })
            .collect()
    }

    #[test]
    fn an_interlude_pushed_aside_by_an_ambush_is_told_one_fight_later() {
        assert_eq!(
            climb(8, Some(2))[2..5],
            [None, Some(WATCH), Some(NIGHTMARE)]
        );
    }

    #[test]
    fn a_ladder_that_grows_on_the_way_never_repeats_an_interlude() {
        assert_eq!(due(8, 4, WATCH), Some(NIGHTMARE));
        assert_eq!(due(10, 5, NIGHTMARE), None);
    }

    #[test]
    fn a_full_ladder_tells_three_different_interludes_before_the_boss() {
        let told = climb(8, None);
        assert_eq!(
            told,
            [
                None,
                None,
                Some(WATCH),
                None,
                Some(NIGHTMARE),
                None,
                None,
                Some(EVE),
                None
            ]
        );
    }

    #[test]
    fn short_ladders_never_repeat_an_interlude() {
        for rivals in 0..12 {
            let told: Vec<u8> = climb(rivals, None).into_iter().flatten().collect();
            assert_eq!(
                told.iter().collect::<std::collections::BTreeSet<_>>().len(),
                told.len(),
                "{rivals} rivals: {told:?}"
            );
            assert_eq!(told.is_empty(), rivals < FEWEST_RIVALS);
        }
    }
}
