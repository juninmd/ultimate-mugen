use super::possession::Possession;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Ally {
    #[default]
    Unasked,
    Solo,
    Joined(usize),
}

pub(crate) struct ArcadeRun {
    pub(crate) ladder: Vec<usize>,
    pub(crate) index: usize,
    pub(crate) boss: Option<usize>,
    pub(crate) ally: Ally,
    pub(crate) possession: Possession,
    pub(crate) rose: bool,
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
            possession: Possession::Unseen,
            rose: false,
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
    use super::ArcadeRun;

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
}
