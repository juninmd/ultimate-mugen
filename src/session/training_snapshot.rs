use super::Session;
use ume_engine::matchs::Match;

#[derive(Clone)]
pub struct TrainingSnapshot {
    pub m: Match,
}

impl Session {
    pub fn save_training_snapshot(&mut self) -> bool {
        if !self.m.training {
            return false;
        }
        self.training_snap = Some(TrainingSnapshot { m: self.m.clone() });
        true
    }

    pub fn load_training_snapshot(&mut self) -> bool {
        let Some(snap) = self.training_snap.clone() else {
            return false;
        };
        self.m = snap.m;
        self.inputs.clear();
        self.over = None;
        self.over_timer = 0.0;
        self.acc = 0.0;
        true
    }

    pub fn has_training_snapshot(&self) -> bool {
        self.training_snap.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::TrainingSnapshot;
    use ume_engine::common::common_def;
    use ume_engine::matchs::Match;
    use ume_engine::matchs::StageInfo;

    #[test]
    fn snapshot_clone_restores_match_state() {
        let mut m = Match::new(common_def(), None, StageInfo::default());
        m.training = true;
        m.game_time = 123;
        let snap = TrainingSnapshot { m: m.clone() };
        m.game_time = 999;
        let restored = snap.m;
        assert_eq!(restored.game_time, 123);
        assert!(restored.training);
    }
}
