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
    pub waiting: bool,
}

pub(crate) struct ArcadeRun {
    pub(crate) ladder: Vec<usize>,
    pub(crate) index: usize,
    pub(crate) boss: Option<usize>,
    pub(crate) ally: Ally,
    pub(crate) hunt: Option<Hunt>,
    route_stages: Option<Vec<Option<usize>>>,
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
            ally: Ally::Unasked,
            hunt: None,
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

    pub(crate) fn stage_override(&self, fight: usize) -> Option<usize> {
        self.route_stages
            .as_ref()
            .and_then(|stages| stages.get(fight))
            .copied()
            .flatten()
    }

    pub(crate) fn hunted(&self) -> bool {
        self.hunt.is_some_and(|hunt| !hunt.waiting && self.index >= hunt.at && self.ladder.get(self.index) == Some(&hunt.foe))
    }

    pub(crate) fn cut_in(&mut self, at: usize, foe: usize) {
        let at = at.min(self.ladder.len());
        self.ladder.insert(at, foe);
        if let Some(stages) = self.route_stages.as_mut() {
            stages.insert(at.min(stages.len()), None);
        }
        if let (Some(slots), Some(cursors)) = (self.route_storyboards.as_mut(), self.storyboard_cursors.as_mut()) {
            slots.insert(at.min(slots.len()), Vec::new());
            cursors.insert(at.min(cursors.len()), 0);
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
    use super::{ArcadeRun, Hunt};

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
    fn a_rung_is_hunted_only_once_the_rival_has_cut_in() {
        let mut run = ArcadeRun::at(vec![1, 7, 9, 9], 1);
        assert!(!run.hunted());
        run.hunt = Some(Hunt { foe: 7, at: 1, waiting: true });
        assert!(!run.hunted());
        run.hunt = Some(Hunt { foe: 7, at: 1, waiting: false });
        assert!(run.hunted());
        run.index = 2;
        assert!(!run.hunted());
    }
}
