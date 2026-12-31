use crate::app::{App, Mode, Screen};
use crate::gfx::get_time;
use crate::tournament::{Bracket, Phase};

const MENU_SLOT: usize = 12;

impl App {
    pub(crate) fn tournament_begin(&mut self, me: usize) {
        let mut pool = self.opponent_pool();
        pool.retain(|&i| !self.reg.chars[i].broken.get());
        if pool.iter().filter(|&&i| !self.reg.chars[i].mugen).count() > 7 {
            pool.retain(|&i| !self.reg.chars[i].mugen);
        }
        let reg = &self.reg;
        let power = |i: usize| {
            let stats = reg.chars[i].stats();
            (stats.attack * stats.life / 100.0) as f32
        };
        let seed = (get_time() * 1000.0) as u64;
        self.tournament = Some(Bracket::new(
            me,
            &pool,
            self.reg.stages.len(),
            self.ai_level,
            seed,
            power,
        ));
        self.sel.0 = me;
        self.story = None;
        self.survival = None;
        self.arcade = None;
        self.tower = None;
        self.team = None;
        self.session = None;
        self.screen = Screen::Tournament { t: 0.0 };
    }

    pub(crate) fn tournament_prepare_fight(&mut self) {
        let Some(bracket) = self.tournament.as_ref() else {
            return;
        };
        let Some(foe) = bracket.foe() else { return };
        self.sel = (bracket.player(), foe, bracket.stage());
        self.team = None;
        self.session = None;
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }

    pub(crate) fn tournament_level(&self) -> Option<i32> {
        if self.mode != Mode::Tournament {
            return None;
        }
        self.tournament.as_ref().map(|b| b.ai_level())
    }

    pub(crate) fn tournament_win(&mut self) {
        if let Some(bracket) = self.tournament.as_mut() {
            bracket.won_round();
        }
        self.tournament_back_to_bracket();
    }

    pub(crate) fn tournament_loss(&mut self) {
        if let Some(bracket) = self.tournament.as_mut() {
            bracket.lost_round();
        }
        self.tournament_back_to_bracket();
    }

    fn tournament_back_to_bracket(&mut self) {
        self.audio.stop_music();
        self.session = None;
        self.screen = Screen::Tournament { t: 0.0 };
    }

    pub(crate) fn tournament_quit(&mut self) {
        self.tournament = None;
        self.session = None;
        self.audio.stop_music();
        self.screen = Screen::Menu { cur: MENU_SLOT };
    }

    pub(crate) fn tournament_confirm(&mut self) {
        match self.tournament.as_ref().map(|b| b.phase) {
            Some(Phase::Ready) => self.tournament_prepare_fight(),
            _ => self.tournament_quit(),
        }
    }
}
