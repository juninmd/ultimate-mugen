use super::possession::Possession;
use ume_engine::matchs::GrudgeRule;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Ally {
    #[default]
    Unasked,
    Solo,
    Joined(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hunt {
    pub foe: usize,
    pub at: usize,
    pub rule: GrudgeRule,
    pub waiting: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArcadeBout {
    pub foe: usize,
    pub won: bool,
    pub boss: bool,
}

pub(crate) struct ArcadeRun {
    pub(crate) ladder: Vec<usize>,
    pub(crate) index: usize,
    pub(crate) boss: Option<usize>,
    pub(crate) gauntlet: bool,
    pub(crate) ally: Ally,
    pub(crate) possession: Possession,
    pub(crate) rose: bool,
    pub(crate) dreaming: bool,
    pub(crate) told: u8,
    pub(crate) hunt: Option<Hunt>,
    pub(crate) throne: Option<GrudgeRule>,
    pub(crate) fate: super::fate::Fate,
    pub(crate) record: Vec<ArcadeBout>,
    pub(crate) chronicle_next: u8,
    pub(super) route_stages: Option<Vec<Option<usize>>>,
    route_storyboards: Option<Vec<Vec<String>>>,
    storyboard_cursors: Option<Vec<usize>>,
    pub(crate) storyboard_player: Option<super::storyboard::Playback>,
    pub(crate) storyboard_after: Option<super::storyboard::After>,
}

impl ArcadeRun {
    pub(crate) fn new(
        ladder: Vec<usize>,
        route_stages: Option<Vec<Option<usize>>>,
        route_storyboards: Option<Vec<Vec<String>>>,
    ) -> Self {
        Self {
            ladder,
            index: 0,
            boss: None,
            gauntlet: false,
            ally: Ally::Unasked,
            possession: Possession::Unseen,
            rose: false,
            dreaming: false,
            told: 0,
            hunt: None,
            throne: None,
            fate: Default::default(),
            record: Vec::new(),
            chronicle_next: 0,
            route_stages,
            storyboard_cursors: route_storyboards
                .as_ref()
                .map(|slots| vec![0; slots.len()]),
            route_storyboards,
            storyboard_player: None,
            storyboard_after: None,
        }
    }

    pub(crate) fn at(ladder: Vec<usize>, index: usize) -> Self {
        Self {
            index,
            ..Self::new(ladder, None, None)
        }
    }

    pub(crate) fn facing(self, boss: Option<usize>) -> Self {
        Self { boss, ..self }
    }

    pub(crate) fn as_gauntlet(self, gauntlet: bool) -> Self {
        Self { gauntlet, ..self }
    }

    pub(crate) fn routed(&self) -> bool {
        self.route_storyboards.is_some()
    }

    pub(crate) fn insert_rung(&mut self, opponent: usize) {
        self.ladder.insert(self.index, opponent);
        if let Some(stages) = self.route_stages.as_mut().filter(|stages| self.index <= stages.len()) {
            stages.insert(self.index, None);
        }
    }

    pub(crate) fn stage_override(&self, fight: usize) -> Option<usize> {
        self.route_stages
            .as_ref()
            .and_then(|stages| stages.get(fight))
            .copied()
            .flatten()
    }

    pub(crate) fn hunted(&self) -> bool {
        !self.dreaming && self.hunt.is_some_and(|hunt| !hunt.waiting && self.index == hunt.at && self.ladder.get(self.index) == Some(&hunt.foe))
    }

    fn throned(&self) -> bool {
        self.boss.is_some() && self.ladder.get(self.index) == self.boss.as_ref()
    }

    pub(crate) fn grudge(&self) -> Option<GrudgeRule> {
        if self.throned() { self.throne } else { self.hunt.filter(|_| self.hunted()).map(|hunt| hunt.rule) }
    }

    pub(crate) fn settled(&self) -> bool {
        self.hunted() || self.ladder.get(self.index + 1) != self.ladder.get(self.index)
    }

    pub(crate) fn encounter(&self) -> usize {
        if self.throned() {
            return self.ladder.iter().position(|&rung| Some(rung) == self.boss).unwrap_or(self.index);
        }
        let same = |rung: &usize| self.ladder.get(*rung) == self.ladder.get(self.index);
        (0..=self.index).rev().take_while(same).last().unwrap_or(self.index)
    }

    pub(crate) fn meeting_point(&self, foe: usize, wanted: usize, end: usize) -> usize {
        let next = self.index + 1;
        let own = (next..wanted.min(self.ladder.len())).find(|&rung| self.ladder[rung] == foe);
        let at = own.unwrap_or(wanted);
        if at < end && self.ladder.get(at - 1) == Some(&foe) { at + 1 } else { at }
    }

    pub(crate) fn cut_in(&mut self, at: usize, foe: usize) {
        let at = at.min(self.ladder.len());
        let own = (at..self.ladder.len()).find(|&rung| self.ladder[rung] == foe);
        if let Some(rung) = own {
            self.ladder.remove(rung);
        }
        self.ladder.insert(at, foe);
        if let Some(stages) = self.route_stages.as_mut() {
            let stage = own.filter(|&rung| rung < stages.len()).and_then(|rung| stages.remove(rung));
            stages.insert(at.min(stages.len()), stage);
        }
        if let (Some(slots), Some(cursors)) = (self.route_storyboards.as_mut(), self.storyboard_cursors.as_mut()) {
            let moved = own.filter(|&rung| rung < slots.len() && rung < cursors.len()).map(|rung| (slots.remove(rung), cursors.remove(rung)));
            let (scenes, cursor) = moved.unwrap_or_default();
            slots.insert(at.min(slots.len()), scenes);
            cursors.insert(at.min(cursors.len()), cursor);
        }
    }

    pub(crate) fn take_storyboard(&mut self, slot: usize) -> Option<String> {
        let path = self.route_storyboards.as_ref()?.get(slot)?.get(
            *self.storyboard_cursors.as_ref()?.get(slot)?,
        )?.clone();
        *self.storyboard_cursors.as_mut()?.get_mut(slot)? += 1;
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::{ArcadeRun, GrudgeRule, Hunt};

    #[test]
    fn a_rung_added_in_the_middle_of_the_climb_keeps_the_stages_of_the_others() {
        let mut run = ArcadeRun::new(vec![1, 2, 9, 9], Some(vec![Some(4), None, None, Some(2)]), None);
        run.index = 2;
        run.insert_rung(7);
        assert_eq!(run.ladder, [1, 2, 7, 9, 9]);
        assert_eq!((0..5).map(|fight| run.stage_override(fight)).collect::<Vec<_>>(), [Some(4), None, None, None, Some(2)]);
        assert!(!run.routed());
    }

    #[test]
    fn stage_overrides_follow_their_planned_fight() {
        let mut run = ArcadeRun::new(
            vec![1, 2, 3],
            Some(vec![Some(4), None, Some(2)]),
            Some(vec![vec!["opening.def".into(), "rival.def".into()], vec![], vec!["ending.def".into()]]),
        );
        assert_eq!(run.stage_override(0), Some(4));
        run.index = 2;
        assert_eq!(run.stage_override(run.index), Some(2));
        assert_eq!(run.stage_override(3), None);
        assert_eq!(run.take_storyboard(0).as_deref(), Some("opening.def"));
        assert_eq!(run.take_storyboard(0).as_deref(), Some("rival.def"));
        assert_eq!(run.take_storyboard(0), None);
        assert_eq!(run.take_storyboard(2).as_deref(), Some("ending.def"));
    }

    #[test]
    fn a_rival_who_cuts_in_keeps_every_planned_stage_and_scene_with_its_own_fight() {
        let mut run = ArcadeRun::new(
            vec![1, 2, 9],
            Some(vec![Some(4), Some(5), Some(6)]),
            Some(vec![vec![], vec!["second.def".into()], vec![], vec!["ending.def".into()]]),
        );
        run.cut_in(1, 7);
        assert_eq!(run.ladder, [1, 7, 2, 9]);
        assert_eq!([0, 1, 2, 3].map(|fight| run.stage_override(fight)), [Some(4), None, Some(5), Some(6)]);
        assert_eq!(run.take_storyboard(1), None);
        assert_eq!(run.take_storyboard(2).as_deref(), Some("second.def"));
        assert_eq!(run.take_storyboard(4).as_deref(), Some("ending.def"));
    }

    #[test]
    fn a_rival_who_still_had_a_rung_moves_it_instead_of_fighting_twice() {
        let mut run = ArcadeRun::at(vec![1, 2, 3, 7, 9], 0);
        run.cut_in(2, 7);
        assert_eq!(run.ladder, [1, 2, 7, 3, 9]);
        let mut staged = ArcadeRun::new(vec![1, 2, 3, 7, 9], Some(vec![Some(1), Some(2), Some(3), Some(7), None]), None);
        staged.cut_in(1, 7);
        assert_eq!(staged.ladder, [1, 7, 2, 3, 9]);
        assert_eq!([0, 1, 2, 3, 4].map(|fight| staged.stage_override(fight)), [Some(1), Some(7), Some(2), Some(3), None]);
        let mut routed = ArcadeRun::new(vec![1, 2, 7, 9], None, Some(vec![vec![], vec![], vec!["seven.def".into()], vec![], vec!["ending.def".into()]]));
        routed.cut_in(1, 7);
        assert_eq!(routed.ladder, [1, 7, 2, 9]);
        assert_eq!(routed.take_storyboard(1).as_deref(), Some("seven.def"));
        assert_eq!(routed.take_storyboard(4).as_deref(), Some("ending.def"));
        assert_eq!(ArcadeRun::at(vec![1, 7, 3, 4, 9], 0).meeting_point(7, 3, 4), 1);
        assert_eq!(ArcadeRun::at(vec![7, 2, 3, 4, 9], 0).meeting_point(7, 1, 4), 2);
        assert_eq!(ArcadeRun::at(vec![1, 2, 7, 4, 9], 2).meeting_point(7, 4, 4), 4);
    }

    #[test]
    fn a_rung_is_hunted_only_once_the_rival_has_cut_in() {
        let rule = GrudgeRule::new(0, 2);
        let mut run = ArcadeRun::at(vec![1, 7, 9, 9], 1).facing(Some(9));
        assert!(!run.hunted() && run.grudge().is_none());
        run.hunt = Some(Hunt { foe: 7, at: 1, rule, waiting: true });
        assert!(!run.hunted());
        run.hunt = Some(Hunt { foe: 7, at: 1, rule, waiting: false });
        assert!(run.hunted() && run.settled());
        assert_eq!(run.grudge(), Some(rule));
        run.index = 2;
        assert!(!run.hunted() && run.grudge().is_none());
        run.throne = Some(GrudgeRule::new(1, 4));
        assert!(!run.settled(), "the boss still has a phase left");
        assert_eq!(run.grudge(), run.throne);
        run.index = 3;
        assert!(run.settled());
        assert_eq!(run.encounter(), 2, "every phase of the boss is the same encounter");
        run.insert_rung(1);
        run.index = 4;
        assert_eq!((run.ladder.clone(), run.encounter()), (vec![1, 7, 9, 1, 9], 2), "a rung between two phases does not start another encounter");
    }
}
