use super::{App, ArcadeRun, Screen};
use crate::app::cutscene::interlude::{DAWN, NIGHTMARE};
use crate::app::Mode;
use crate::i18n::tr3;

impl ArcadeRun {
    fn sleeps(&mut self, asleep: bool, hero: usize) -> Option<usize> {
        self.dreaming = asleep;
        if asleep {
            Some(hero)
        } else {
            self.ladder.get(self.index).copied()
        }
    }
}

impl App {
    pub(crate) fn dreaming(&self) -> bool {
        self.mode == Mode::Arcade && self.arcade.as_ref().is_some_and(|run| run.dreaming)
    }

    pub(crate) fn fights_its_own_body(&self) -> bool {
        self.dreaming() || self.faces_the_puppet_alone()
    }

    pub(crate) fn borrowed_body(&self) -> Option<usize> {
        self.puppet().or(self.dreaming().then_some(self.sel.0))
    }

    pub(crate) fn own_body_label(&self) -> Option<&'static str> {
        if self.dreaming() {
            return Some(tr3(
                "ARCADE · PRÉ-CHEFE: O SEU PESADELO",
                "ARCADE · PRE-BOSS: YOUR NIGHTMARE",
                "ARCADE · PREJEFE: TU PESADILLA",
            ));
        }
        self.puppet().map(|_| {
            tr3(
                "ARCADE · O SEU LUTADOR, POSSUÍDO",
                "ARCADE · YOUR FIGHTER, POSSESSED",
                "ARCADE · TU LUCHADOR, POSEÍDO",
            )
        })
    }

    fn faces(&mut self, asleep: bool) {
        let hero = self.sel.0;
        let Some(foe) = self
            .arcade
            .as_mut()
            .and_then(|run| run.sleeps(asleep, hero))
        else {
            return;
        };
        self.sel.1 = foe;
        if let Some(team) = self.team.as_mut() {
            team.members[1] = vec![foe];
        }
    }

    pub(crate) fn falls_asleep(&mut self, kind: u8) -> bool {
        if kind != NIGHTMARE || self.arcade.is_none() {
            return false;
        }
        self.faces(true);
        self.screen = Screen::Vs { t: 0.0, step: 0 };
        true
    }

    pub(crate) fn wakes_up(&mut self) -> bool {
        if !self.dreaming() {
            return false;
        }
        self.faces(false);
        self.audio.stop_music();
        self.screen = Screen::Cutscene {
            kind: DAWN,
            page: 0,
            t: 0.0,
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dream_borrows_the_rung_and_gives_the_same_rival_back() {
        let mut run = ArcadeRun::at(vec![1, 2, 3, 9, 9], 2).facing(Some(9));
        assert_eq!((run.sleeps(true, 7), run.dreaming), (Some(7), true));
        assert_eq!((run.sleeps(false, 7), run.dreaming), (Some(3), false));
        assert_eq!(
            (run.ladder, run.index),
            (vec![1, 2, 3, 9, 9], 2),
            "the climb counts its fights as before"
        );
    }

    #[test]
    fn a_grudge_of_the_waiting_rival_stays_out_of_the_dream() {
        let rule = ume_engine::matchs::GrudgeRule::new(0, 2);
        let mut run = ArcadeRun::at(vec![1, 7, 9], 1).facing(Some(9));
        run.hunt = Some(super::super::Hunt {
            foe: 7,
            at: 1,
            rule,
            waiting: false,
        });
        run.sleeps(true, 4);
        assert_eq!(run.grudge(), None);
        run.sleeps(false, 4);
        assert_eq!(run.grudge(), Some(rule));
    }
}
