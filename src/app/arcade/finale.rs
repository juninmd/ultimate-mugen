use crate::app::{App, Mode};
use crate::session::Session;
use crate::settings::Rules;
use crate::stages::finale::Arena;
use ume_engine::matchs::Rite;

const LAST_TRIAL: u8 = 21;
pub(crate) const AUDIENCE: u8 = 22;

pub(crate) fn boss_rungs(ladder: &[usize], index: usize, boss: Option<usize>) -> usize {
    match ladder.get(index) {
        Some(&rung) if Some(rung) == boss => ladder[..=index]
            .iter()
            .filter(|&&other| other == rung)
            .count(),
        _ => 0,
    }
}

const BOSS_ROUNDS_TO_WIN: i32 = 2;

fn ladder_rules(rules: Rules, boss: bool) -> Rules {
    let rounds_to_win = if boss {
        rules.rounds_to_win.max(BOSS_ROUNDS_TO_WIN)
    } else {
        1
    };
    Rules {
        rounds_to_win,
        single_round: !boss,
        final_boss: boss,
        ..rules
    }
}

fn ambushed(rules: &Rules) -> bool {
    rules.grudge.is_some() && !rules.final_boss
}

impl App {
    pub(crate) fn arcade_rules(&self, rules: Rules) -> Rules {
        if self.mode != Mode::Arcade {
            return rules;
        }
        Rules {
            grudge: self.arcade_grudge().or(self.usurper_grudge()),
            fate: self.fate_rule(),
            ..ladder_rules(rules, self.arcade_boss_phase() > 0)
        }
    }

    pub(crate) fn arcade_boss_phase(&self) -> usize {
        match &self.arcade {
            Some(run) if self.mode == Mode::Arcade && !run.dreaming => {
                boss_rungs(&run.ladder, run.index, self.boss_idx())
            }
            _ => 0,
        }
    }

    pub(crate) fn final_arena(&self) -> Option<Arena> {
        if self.dreaming() && cfg!(feature = "builtin-stages") {
            return Some(crate::boss::dream_arena(
                &self.reg.chars[self.boss_idx()?].id,
            ));
        }
        let phase = if self.faces_the_puppet_alone() || self.meets_the_usurper() {
            1
        } else {
            self.arcade_boss_phase()
        };
        let run = self.arcade.as_ref()?;
        if !cfg!(feature = "builtin-stages") || run.stage_override(run.index).is_some() {
            return None;
        }
        if run.gauntlet {
            if phase == 0 {
                let opponent = *run.ladder.get(run.index)?;
                return Some(crate::boss::saga::house_arena(&self.reg.chars[opponent].id));
            }
            if phase == 1 {
                return Some(crate::stages::finale::HOUSE_ECLIPSE);
            }
        }
        if phase == 0 {
            return None;
        }
        Some(crate::boss::final_arena(
            &self.reg.chars[self.boss_idx()?].id,
            phase,
        ))
    }

    pub(crate) fn fight_stage_name(&self) -> &str {
        if self.mode == Mode::Arena3d {
            return crate::app::arena3d::RING_NAME;
        }
        self.final_arena()
            .map_or(&self.reg.stages[self.sel.2].name, |arena| arena.name)
    }

    pub(crate) fn fight_stage_job(&self) -> crate::registry::StageJob {
        match self.final_arena() {
            Some(arena) => crate::registry::StageJob::finale(self.sel.2, arena),
            None => self.reg.prepare_stage(self.sel.2),
        }
    }

    pub(crate) fn rite_rungs(&self, boss: usize) -> usize {
        crate::boss::rites(&self.reg.chars[boss].id).len()
    }

    pub(crate) fn phase_scene(&self, phase: usize) -> u8 {
        if let Some(rite) = self.boss_rite() {
            crate::ordeal_stage::prefetch(rite);
            return if rite == Rite::Court {
                AUDIENCE
            } else {
                LAST_TRIAL
            };
        }
        match phase {
            3.. => 4,
            2 => 3,
            _ => 1,
        }
    }

    pub(crate) fn boss_rite(&self) -> Option<Rite> {
        let boss = self
            .arcade
            .as_ref()
            .and_then(|run| run.ladder.get(run.index));
        boss.and_then(|&boss| crate::boss::rite(&self.reg.chars[boss].id, self.arcade_boss_phase()))
    }

    pub(crate) fn finale_tune(&self, session: &mut Session, phase: usize) {
        self.possession_tune(session);
        self.nemesis_sharpens(session);
        self.fate_tune(session);
        let rite = self.boss_rite();
        if rite.is_some() {
            session.m.open_every_round_in_form(u8::MAX);
        } else if phase >= 2 {
            session.m.open_every_round_in_form(phase.min(3) as u8);
        }
        if phase == 0 {
            if self.meets_flagged_boss()
                && !ambushed(&self.fight_rules)
                && !self.fight_rules.fate.nightmare
            {
                session.m.grant_arcade_boss_life();
            }
            return;
        }
        self.tune_phase(session, phase);
        session.m.grant_arcade_boss_life();
        if let Some(rite) = rite.filter(|&rite| session.m.enable_ordeal(rite)) {
            crate::ordeal_stage::take_over(session, rite);
        }
    }

    fn meets_flagged_boss(&self) -> bool {
        let rival = self.reg.chars.get(self.sel.1);
        self.mode == Mode::Arcade
            && self.puppet().is_none()
            && rival.is_some_and(|c| c.boss && crate::boss::is_final_boss(&c.id, true))
    }

    fn tune_phase(&self, session: &mut Session, phase: usize) {
        let id = self.reg.chars.get(self.sel.1).map_or("", |c| c.id.as_str());
        let Some(profile) = crate::boss::profile(id) else {
            return;
        };
        let Some(step) = profile
            .phases
            .get((phase - 1).min(profile.phases.len() - 1))
        else {
            return;
        };
        if let Some(fighter) = session
            .m
            .fighters
            .iter_mut()
            .find(|f| !f.is_helper && f.side == 1)
        {
            let strength = if self.boss_rite().is_some() {
                1.0
            } else {
                fighter.attack_mul
            };
            fighter.attack_mul = strength * step.attack_mul;
            fighter.defence_mul *= step.defence_mul;
            fighter.life_max *= step.life_mul;
            fighter.life = fighter.life_max;
            fighter.power = fighter.power_max;
        }
        if let Some(crate::session::Pilot::Cpu(ai)) = session.pilots.get_mut(1) {
            ai.level = step.ai as i32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_villain_in_ambush_keeps_one_life_bar_live_and_in_the_replay() {
        let grudge = Some(ume_engine::matchs::GrudgeRule::new(0, 2));
        assert!(ambushed(&Rules {
            grudge,
            ..Rules::default()
        }));
        assert!(!ambushed(&Rules {
            grudge,
            final_boss: true,
            ..Rules::default()
        }));
        assert!(!ambushed(&Rules::default()));
    }

    #[test]
    fn opponents_fall_in_one_round_and_the_boss_always_has_a_second_one() {
        for (chosen, single_round, boss_rounds) in [(1, false, 2), (2, true, 2), (3, false, 3)] {
            let rules = Rules {
                rounds_to_win: chosen,
                single_round,
                ..Rules::default()
            };
            let (rival, boss) = (ladder_rules(rules, false), ladder_rules(rules, true));
            assert_eq!((rival.rounds_to_win, rival.final_boss), (1, false));
            assert_eq!(
                (boss.rounds_to_win, boss.single_round, boss.final_boss),
                (boss_rounds, false, true)
            );
        }
    }

    #[test]
    fn phases_count_only_the_boss_rungs_already_reached() {
        let ladder = [4, 7, 9, 9, 9];
        let phases: Vec<usize> = (0..6)
            .map(|index| boss_rungs(&ladder, index, Some(9)))
            .collect();
        assert_eq!(phases, [0, 0, 1, 2, 3, 0]);
        assert_eq!(boss_rungs(&ladder, 2, None), 0);
    }
}
