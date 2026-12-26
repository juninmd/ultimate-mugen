use crate::app::App;

pub(crate) fn stage_index(
    stages: usize,
    route_stage: Option<usize>,
    index: usize,
    is_boss: bool,
    boss_count: usize,
    spirit_stage: Option<usize>,
    boss_stage: usize,
) -> usize {
    if let Some(stage) = route_stage {
        return stage;
    }
    if stages == 0 {
        return 0;
    }
    if boss_count >= 2 {
        spirit_stage.unwrap_or(0)
    } else if is_boss {
        boss_stage
    } else {
        (index * 3 + 1) % stages
    }
}

impl App {
    pub(crate) fn arcade_stage_for(
        &self,
        index: usize,
        opponent: usize,
        is_boss: bool,
        boss_count: usize,
    ) -> usize {
        let route_stage = self
            .arcade
            .as_ref()
            .and_then(|run| run.stage_override(index));
        let spirit_stage = self
            .reg
            .stages
            .iter()
            .position(|stage| stage.id.contains("spirit"));
        let boss_stage = if is_boss {
            self.boss_stage_idx(opponent)
        } else {
            0
        };
        stage_index(
            self.reg.stages.len(),
            route_stage,
            index,
            is_boss,
            boss_count,
            spirit_stage,
            boss_stage,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::stage_index;

    #[test]
    fn first_fight_uses_the_same_automatic_rotation_as_later_fights() {
        for stages in [2usize, 5, 8, 21] {
            let first = stage_index(stages, None, 0, false, 0, Some(3), 1);
            assert_eq!(first, 1 % stages);
            for index in 1..12 {
                assert_eq!(
                    stage_index(stages, None, index, false, 0, Some(3), 1),
                    (index * 3 + 1) % stages
                );
            }
        }
    }

    #[test]
    fn route_boss_and_spirit_overrides_keep_priority() {
        assert_eq!(stage_index(8, Some(6), 0, false, 0, Some(3), 2), 6);
        assert_eq!(stage_index(8, None, 2, true, 1, Some(3), 2), 2);
        assert_eq!(stage_index(8, None, 3, true, 2, Some(3), 2), 3);
        assert_eq!(stage_index(8, None, 3, true, 3, None, 2), 0);
        assert_eq!(stage_index(0, None, 0, false, 0, None, 0), 0);
    }
}
