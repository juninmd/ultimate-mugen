use super::*;

fn bare(id: &str) -> &str {
    id.strip_prefix("umf:").unwrap_or(id)
}

impl App {
    fn story_stage(&self, key: &str) -> Option<usize> {
        self.reg.stages.iter().position(|stage| {
            let id = bare(&stage.id);
            let id = id.strip_prefix("native:").unwrap_or(id);
            id.eq_ignore_ascii_case(key)
        })
    }

    pub(crate) fn story_ladder(
        &self,
        me: usize,
        mate: Option<usize>,
        boss: Option<usize>,
        pool: &[usize],
    ) -> Option<(Vec<usize>, Vec<Option<usize>>)> {
        let encounters = crate::boss::story::encounters(&self.player_char_id());
        if encounters.is_empty() {
            return None;
        }
        let mut ladder = Vec::new();
        let mut stages = Vec::new();
        for encounter in encounters {
            let Some(index) = pool.iter().copied().find(|&i| {
                i != me
                    && Some(i) != mate
                    && Some(i) != boss
                    && bare(&self.reg.chars[i].id) == encounter.rival
            }) else {
                continue;
            };
            if ladder.contains(&index) {
                continue;
            }
            ladder.push(index);
            stages.push(self.story_stage(encounter.stage));
        }
        if ladder.is_empty() {
            return None;
        }
        for &index in pool {
            if ladder.len() >= 8 {
                break;
            }
            if index != me && Some(index) != mate && Some(index) != boss && !ladder.contains(&index)
            {
                ladder.push(index);
                stages.push(None);
            }
        }
        Some((ladder, stages))
    }

    pub(crate) fn story_rival_cue(&self, index: usize) -> bool {
        if index == 0 {
            return false;
        }
        let Some(run) = self.arcade.as_ref() else {
            return false;
        };
        let Some(&opponent) = run.ladder.get(index) else {
            return false;
        };
        let rival = bare(&self.reg.chars[opponent].id);
        crate::boss::story::story_for(&self.player_char_id()).is_some_and(|story| {
            story
                .rivals
                .iter()
                .any(|encounter| encounter.rival == rival)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::bare;

    #[test]
    fn story_helpers_read_native_ids_and_stage_ids() {
        assert_eq!(bare("umf:kaito"), "kaito");
        assert_eq!(bare("native:dojo"), "native:dojo");
        assert_eq!(bare("native:dojo").trim_start_matches("native:"), "dojo");
    }
}
