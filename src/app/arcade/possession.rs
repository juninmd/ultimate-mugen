use super::{App, Screen, Team};
use crate::app::cutscene::possession::{CHALLENGER, CHAMPION_PICK, FREED, POSSESSION, TOGETHER};
use crate::app::Mode;
use crate::session::{Pilot, Session};

const PUPPET_LIFE_BESIDE_THE_BOSS: f32 = 0.6;
const PUPPET_LEVEL_BESIDE_THE_BOSS: i32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Possession {
    #[default]
    Unseen,
    Taken,
    Held(usize),
    Freed(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Take,
    Join(usize),
    Free(usize),
}

fn turn(state: Possession, boss_count: usize, possessor: bool) -> Option<Turn> {
    match (state, boss_count) {
        (Possession::Unseen, 2) if possessor => Some(Turn::Take),
        (Possession::Held(puppet), 2) => Some(Turn::Join(puppet)),
        (Possession::Held(puppet), 3..) => Some(Turn::Free(puppet)),
        _ => None,
    }
}

fn led_by(leader: usize, squad: Option<&Team>) -> Vec<usize> {
    let others = squad.map_or(&[][..], |team| team.members[0].get(1..).unwrap_or_default());
    [&[leader], others].concat()
}

impl App {
    pub(crate) fn puppet(&self) -> Option<usize> {
        match self
            .arcade
            .as_ref()
            .filter(|_| self.mode == Mode::Arcade)?
            .possession
        {
            Possession::Held(puppet) => Some(puppet),
            _ => None,
        }
    }

    pub(crate) fn champion(&self) -> Option<usize> {
        match self.arcade.as_ref()?.possession {
            Possession::Freed(champion) => Some(champion),
            _ => None,
        }
    }

    pub(crate) fn faces_the_puppet_alone(&self) -> bool {
        self.puppet().is_some() && self.arcade_boss_phase() == 0
    }

    fn thief_of_this_run(&self) -> Option<usize> {
        let partner = self
            .boss_pick_mate()
            .filter(|&mate| Some(mate) != self.arcade_ally());
        self.body_thief(&self.final_bosses(self.sel.0, partner))
    }

    pub(super) fn possession_turn(&mut self, boss_count: usize) -> bool {
        let Some(run) = self.arcade.as_ref() else {
            return false;
        };
        let possessor = !run.routed() && run.boss.is_some() && run.boss == self.thief_of_this_run();
        let Some(turn) = turn(
            run.possession,
            boss_count,
            possessor && !self.ally_candidates().is_empty(),
        ) else {
            return false;
        };
        let kind = match turn {
            Turn::Take => {
                let hero = self.sel.0;
                if let Some(run) = self.arcade.as_mut() {
                    run.insert_rung(hero);
                    run.possession = Possession::Taken;
                }
                POSSESSION
            }
            Turn::Join(puppet) => {
                self.team = Some(Team::new(
                    led_by(self.sel.0, self.team.as_ref()),
                    vec![self.sel.1, puppet],
                    true,
                ));
                TOGETHER
            }
            Turn::Free(puppet) => {
                let champion = self.sel.0;
                self.give_back(puppet);
                if let Some(run) = self.arcade.as_mut() {
                    run.possession = Possession::Freed(champion);
                }
                FREED
            }
        };
        self.screen = Screen::Cutscene {
            kind,
            page: 0,
            t: 0.0,
        };
        true
    }

    fn give_back(&mut self, puppet: usize) {
        self.sel.0 = puppet;
        let squad = led_by(puppet, self.team.as_ref());
        self.team = (squad.len() > 1).then(|| Team::new(squad, vec![self.sel.1], true));
    }

    pub(crate) fn answer_champion(&mut self, champion: usize) {
        let puppet = self.sel.0;
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        run.possession = Possession::Held(puppet);
        self.sel = (champion, puppet, self.sel.2);
        if self.team.is_some() {
            self.team = Some(Team::new(
                led_by(champion, self.team.as_ref()),
                vec![puppet],
                true,
            ));
        }
        self.screen = Screen::Cutscene {
            kind: CHALLENGER,
            page: 0,
            t: 0.0,
        };
    }

    pub(crate) fn choose_champion(&mut self) {
        self.screen = Screen::Cutscene {
            kind: CHAMPION_PICK,
            page: 0,
            t: 0.0,
        };
    }

    pub(super) fn leave_the_puppet(&mut self) {
        if let Some(puppet) = self.puppet() {
            self.sel.0 = puppet;
        }
    }

    pub(super) fn possession_tune(&self, session: &mut Session) {
        if self.puppet().is_none() {
            return;
        }
        if self.faces_the_puppet_alone() {
            session.m.possess(0, 1.0);
        } else {
            session.m.possess(1, PUPPET_LIFE_BESIDE_THE_BOSS);
            let puppet = session.m.roots().position(|f| f.possessed);
            if let Some(Pilot::Cpu(ai)) = puppet.and_then(|slot| session.pilots.get_mut(slot)) {
                ai.level = ai.level.min(PUPPET_LEVEL_BESIDE_THE_BOSS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_is_taken_after_the_first_phase_and_given_back_before_the_third() {
        assert_eq!(turn(Possession::Unseen, 1, true), None);
        assert_eq!(turn(Possession::Unseen, 2, true), Some(Turn::Take));
        assert_eq!(turn(Possession::Held(4), 2, true), Some(Turn::Join(4)));
        assert_eq!(turn(Possession::Held(4), 3, true), Some(Turn::Free(4)));
        assert_eq!(turn(Possession::Freed(7), 3, true), None);
        assert_eq!(turn(Possession::Freed(7), 4, true), None);
    }

    #[test]
    fn a_villain_who_is_not_the_thief_leaves_the_body_alone() {
        assert_eq!(turn(Possession::Unseen, 2, false), None);
    }

    #[test]
    fn whoever_fights_beside_the_player_stays_when_the_leader_changes() {
        assert_eq!(led_by(9, None), [9]);
        assert_eq!(
            led_by(9, Some(&Team::new(vec![1, 2, 3], vec![5], true))),
            [9, 2, 3]
        );
        assert_eq!(led_by(9, Some(&Team::new(vec![1], vec![5], true))), [9]);
    }
}
