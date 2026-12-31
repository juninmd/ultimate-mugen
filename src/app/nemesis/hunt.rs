use super::*;
use crate::app::arcade::Hunt;
use crate::session::Session;
use ume_engine::matchs::GrudgeRule;

const RIVAL_PILOT: usize = 1;

fn rung_after(now: usize, dice: usize, end: usize) -> usize {
    (now + 2 + dice % 2).min(end).max(now + 1)
}

fn first_rung(dice: usize, end: usize) -> usize {
    (1 + dice % 3).min(end)
}

impl App {
    fn ladder_end(&self) -> usize {
        let boss = self.boss_idx();
        self.arcade.as_ref().map_or(0, |run| {
            run.ladder
                .iter()
                .position(|&foe| Some(foe) == boss)
                .unwrap_or(run.ladder.len())
        })
    }

    fn dice(&self) -> usize {
        (get_time() * 1000.0) as usize
    }

    pub(crate) fn nemesis_plans_an_ambush(&mut self) {
        self.nemesis.grown.clear();
        let (me, boss, end) = (self.sel.0, self.boss_idx(), self.ladder_end());
        let mates = self
            .team
            .as_ref()
            .map(|team| team.members[0].clone())
            .unwrap_or_default();
        let alone = self
            .arcade
            .as_ref()
            .is_some_and(|run| run.ladder.contains(&me));
        let able = |i: usize| (i != me || alone) && !mates.contains(&i) && Some(i) != boss;
        let hunter = self
            .nemesis
            .kept
            .hunter(|nemesis| self.nemesis_slot(nemesis).is_some_and(able));
        let hunter = hunter.and_then(|nemesis| Some((self.nemesis_slot(nemesis)?, nemesis.rule())));
        let throne = boss
            .and_then(|boss| {
                self.nemesis
                    .kept
                    .hunter(|nemesis| self.nemesis_slot(nemesis) == Some(boss))
            })
            .map(Nemesis::rule);
        let dice = self.dice();
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        run.throne = throne;
        run.hunt = hunter.filter(|_| end > 0).map(|(foe, rule)| Hunt {
            foe,
            at: run.meeting_point(foe, first_rung(dice, end), end),
            rule,
            waiting: true,
        });
    }

    pub(super) fn nemesis_marks_the_ladder(&mut self, who: usize) {
        let (end, dice, boss) = (self.ladder_end(), self.dice(), self.boss_idx());
        let Some(rule) = self
            .nemesis
            .kept
            .of(self.nemesis_id(who))
            .map(Nemesis::rule)
        else {
            return;
        };
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        if let Some(hunt) = run.hunt.as_mut() {
            if hunt.waiting && hunt.foe == who {
                hunt.rule = rule;
            }
        } else if Some(who) != boss && run.index < end && run.fate.usurper != Some(who) {
            run.hunt = Some(Hunt {
                foe: who,
                at: run.meeting_point(who, rung_after(run.index, dice, end), end),
                rule,
                waiting: true,
            });
        }
    }

    pub(crate) fn nemesis_cuts_in(&mut self) {
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        let Some(hunt) = run
            .hunt
            .filter(|hunt| hunt.waiting && hunt.at == run.index + 1)
        else {
            return;
        };
        run.cut_in(hunt.at, hunt.foe);
        run.hunt = Some(Hunt {
            waiting: false,
            ..hunt
        });
    }

    pub(crate) fn nemesis_steps_in(&mut self, is_boss: bool) -> bool {
        let Some(run) = self.arcade.as_ref().filter(|run| run.hunted() && !is_boss) else {
            return false;
        };
        let Some(nemesis) = self
            .nemesis
            .kept
            .of(self.nemesis_id(run.ladder[run.index]))
            .cloned()
        else {
            return false;
        };
        self.nemesis.told = Some(Told {
            nemesis,
            who: self.sel.1,
            rise: Rise::Stronger,
            still: None,
        });
        self.screen = AMBUSH_PAGE;
        true
    }

    pub(crate) fn arcade_grudge(&self) -> Option<GrudgeRule> {
        let arcade = self.mode == Mode::Arcade && self.replaying.is_none();
        self.arcade
            .as_ref()
            .filter(|_| arcade)
            .and_then(crate::app::arcade::ArcadeRun::grudge)
    }

    pub(crate) fn nemesis_sharpens(&self, session: &mut Session) {
        if let Some(rule) = self.arcade_grudge() {
            session.sharpen(RIVAL_PILOT, (i32::from(rule.level) + 1) / 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ambush_always_comes_after_a_breather_and_before_the_final_boss() {
        for dice in 0..6 {
            for now in 0..7 {
                let rung = rung_after(now, dice, 8);
                assert!(rung > now && rung <= 8, "{now} {dice}");
            }
            assert_eq!(rung_after(7, dice, 8), 8);
            assert!((1..=3).contains(&first_rung(dice, 8)));
            assert_eq!(first_rung(dice, 1), 1);
        }
    }
}
