use super::fate::USURPER_GRUDGE;
use super::{App, ArcadeRun};
use crate::usurper::Usurper;
use ume_engine::matchs::GrudgeRule;

const FEWEST_BEFORE_A_USURPER: usize = 3;

impl ArcadeRun {
    pub(super) fn before_the_boss(&self) -> usize {
        let boss = self.ladder.iter().position(|&rung| Some(rung) == self.boss);
        boss.unwrap_or(self.ladder.len())
    }

    pub(super) fn usurper_rung(&self) -> Option<usize> {
        let who = self.fate.usurper?;
        self.ladder[..self.before_the_boss()]
            .iter()
            .rposition(|&rung| rung == who)
    }

    pub(super) fn climb(&self) -> usize {
        self.before_the_boss() - usize::from(self.fate.usurper.is_some())
    }

    fn keep_the_last_rung_for(&mut self, who: usize) {
        let mut end = self.before_the_boss();
        let own = self.ladder[..end].iter().position(|&rung| rung == who);
        if let Some(rung) = own {
            self.ladder.remove(rung);
            end -= 1;
        }
        self.ladder.insert(end, who);
        if let Some(stages) = self.route_stages.as_mut() {
            if let Some(rung) = own.filter(|&rung| rung < stages.len()) {
                stages.remove(rung);
            }
            stages.insert(end.min(stages.len()), None);
        }
    }
}

impl App {
    pub(crate) fn meets_the_usurper(&self) -> bool {
        self.fated()
            .is_some_and(|run| !run.dreaming && run.usurper_rung() == Some(run.index))
    }

    pub(crate) fn usurper_grudge(&self) -> Option<GrudgeRule> {
        self.meets_the_usurper().then_some(USURPER_GRUDGE)
    }

    pub(crate) fn usurper_takes_the_last_rung(&mut self) {
        let Some(usurper) = Usurper::load() else {
            return;
        };
        let who = (0..self.reg.chars.len()).find(|&i| {
            crate::boss::clean_id(&self.reg.chars[i].id) == usurper.id
                && !self.reg.chars[i].broken.get()
        });
        let mates = self
            .team
            .as_ref()
            .map(|team| team.members[0].clone())
            .unwrap_or_default();
        let Some(who) = who.filter(|who| *who == self.sel.0 || !mates.contains(who)) else {
            return;
        };
        let able = |run: &ArcadeRun| {
            run.boss != Some(who)
                && run.before_the_boss() >= FEWEST_BEFORE_A_USURPER
                && run.hunt.is_none_or(|hunt| hunt.foe != who)
        };
        if !self.fated().is_some_and(able) {
            return;
        }
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        run.keep_the_last_rung_for(who);
        run.fate.usurper = Some(who);
        let first = run.ladder[0];
        self.sel.1 = first;
        if let Some(team) = self.team.as_mut() {
            team.members[1] = vec![first];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usurper_waits_right_before_the_boss_and_fights_only_once() {
        let mut run = ArcadeRun::new(
            vec![1, 7, 3, 9, 9],
            Some(vec![Some(4), Some(5), None, None, None]),
            None,
        )
        .facing(Some(9));
        run.keep_the_last_rung_for(7);
        run.fate.usurper = Some(7);
        assert_eq!(run.ladder, [1, 3, 7, 9, 9]);
        assert_eq!(
            (0..5)
                .map(|fight| run.stage_override(fight))
                .collect::<Vec<_>>(),
            [Some(4), None, None, None, None]
        );
        assert_eq!((run.usurper_rung(), run.climb()), (Some(2), 2));
        let mut stranger = ArcadeRun::new(vec![1, 3, 9], None, None).facing(Some(9));
        stranger.keep_the_last_rung_for(7);
        assert_eq!(
            (stranger.ladder.clone(), stranger.usurper_rung()),
            (vec![1, 3, 7, 9], None)
        );
    }
}
