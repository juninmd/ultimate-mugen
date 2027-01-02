use super::chronicle::RunLog;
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
    pub(crate) fate: super::fate::Fate, pub(crate) chronicle: RunLog,
    pub(crate) destiny: u8,
    pub(super) route_stages: Option<Vec<Option<usize>>>,
    route_storyboards: Option<Vec<Vec<String>>>,
    storyboard_cursors: Option<Vec<usize>>,
    pub(crate) storyboard_player: Option<super::storyboard::Playback>,
    pub(crate) storyboard_after: Option<super::storyboard::After>,
    pub(crate) rivalry_after: Option<super::rivalry::RivalAfter>,
    pub(crate) rivalry_done: Option<usize>,
    pub(crate) word_rung: Option<usize>,
    pub(crate) word_resume: Option<usize>,
    pub(crate) defeat_word_rung: Option<usize>,
    pub(crate) defeat_word_resume: Option<usize>,
    pub(crate) dispatch_rung: Option<usize>,
    pub(crate) rival_interrupt_done: bool,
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
            fate: Default::default(), chronicle: RunLog::default(),
            destiny: 0,
            route_stages,
            storyboard_cursors: route_storyboards
                .as_ref()
                .map(|slots| vec![0; slots.len()]),
            route_storyboards,
            storyboard_player: None,
            storyboard_after: None,
            rivalry_after: None,
            rivalry_done: None,
            word_rung: None,
            word_resume: None,
            defeat_word_rung: None,
            defeat_word_resume: None,
            dispatch_rung: None,
            rival_interrupt_done: false,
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
#[path = "run_tests.rs"]
mod tests;
