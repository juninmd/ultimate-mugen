use crate::app::cutscene::possession::{CHALLENGER, FREED, POSSESSION, TOGETHER};
use crate::app::cutscene::interlude::{AFTER, EVE, NIGHTMARE, RISE, WATCH};
use crate::app::{App, Mode, Screen};

const FEWEST_RIVALS: usize = 3;

pub(super) fn due(rivals: usize, wins: usize) -> Option<u8> {
    if rivals < FEWEST_RIVALS || wins == 0 {
        return None;
    }
    if wins + 1 == rivals {
        Some(EVE)
    } else if wins == rivals / 2 {
        Some(NIGHTMARE)
    } else if wins == rivals / 4 {
        Some(WATCH)
    } else {
        None
    }
}

impl App {
    pub(crate) fn arcade_interlude(&self, wins: usize) -> Option<u8> {
        let run = self.arcade.as_ref().filter(|run| self.mode == Mode::Arcade && !run.routed())?;
        let boss = self.boss_idx()?;
        let rivals = run.ladder.iter().position(|&rung| rung == boss)?;
        due(rivals, wins)
    }

    pub(crate) fn rival_waits(&self) -> bool {
        self.arcade.as_ref().is_some_and(|run| self.story_rival_cue(run.index))
    }

    pub(crate) fn beaten_rival(&self) -> Option<usize> {
        let run = self.arcade.as_ref()?;
        run.ladder.get(run.index.checked_sub(1)?).copied()
    }

    pub(crate) fn next_boss(&self) -> Option<usize> {
        let next = self.boss_progression.current_boss_id(&self.player_char_id());
        let beaten = self.boss_idx();
        (0..self.reg.chars.len()).find(|&i| crate::boss::clean_id(&self.reg.chars[i].id) == next && !self.reg.chars[i].broken.get()).filter(|&i| Some(i) != beaten)
    }

    pub(crate) fn scene_boss(&self, kind: u8) -> Option<usize> {
        match kind {
            0 | WATCH | NIGHTMARE | EVE | CHALLENGER => self.boss_idx(),
            AFTER => self.next_boss(),
            _ => Some(self.sel.1),
        }
    }

    pub(crate) fn scene_guests(&self, kind: u8) -> [Option<usize>; 2] {
        match kind {
            WATCH | EVE => [self.beaten_rival(), None],
            NIGHTMARE | POSSESSION => [None, Some(self.sel.0)],
            CHALLENGER | TOGETHER => [None, self.puppet()],
            FREED => [self.champion(), None],
            _ => [None, None],
        }
    }

    pub(crate) fn rises_again(&mut self, winner: usize) -> bool {
        if winner != 1 || self.arcade_boss_phase() == 0 {
            return false;
        }
        let Some(run) = self.arcade.as_mut().filter(|run| !run.rose) else { return false };
        run.rose = true;
        self.session = None;
        self.screen = Screen::Cutscene { kind: RISE, page: 0, t: 0.0 };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_ladder_tells_three_different_interludes_before_the_boss() {
        let told: Vec<_> = (0..=8).map(|wins| due(8, wins)).collect();
        assert_eq!(told, [None, None, Some(WATCH), None, Some(NIGHTMARE), None, None, Some(EVE), None]);
    }

    #[test]
    fn short_ladders_never_repeat_an_interlude() {
        for rivals in 0..12 {
            let told: Vec<u8> = (0..=rivals).filter_map(|wins| due(rivals, wins)).collect();
            assert_eq!(told.iter().collect::<std::collections::BTreeSet<_>>().len(), told.len(), "{rivals} rivals: {told:?}");
            assert_eq!(told.is_empty(), rivals < FEWEST_RIVALS);
        }
    }
}
