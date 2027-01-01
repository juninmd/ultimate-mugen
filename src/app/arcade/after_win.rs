use crate::app::arcade::storyboard::After as ArcadeAfterStoryboard;
use crate::app::{App, Screen};

impl App {
    pub(in crate::app) fn arcade_progress_after_win(&mut self, winner: usize, cur: usize) -> bool {
        let boss = self.boss_idx();
        let mut next_action = None;
        if let Some(run) = self.arcade.as_mut() {
            if run.index < run.ladder.len() {
                run.index += 1;
                if run.index < run.ladder.len() {
                    let is_boss = Some(run.ladder[run.index]) == boss;
                    let boss_cnt = if is_boss {
                        run.ladder[..=run.index]
                            .iter()
                            .filter(|&&x| Some(x) == boss)
                            .count()
                    } else {
                        0
                    };
                    next_action =
                        Some((run.index, run.ladder[run.index], is_boss, boss_cnt, false));
                } else if !self.ending_shown && boss.is_some_and(|b| run.ladder.last() == Some(&b))
                {
                    self.ending_shown = true;
                    next_action = Some((run.index, 0, false, 0, true));
                }
            }
        }
        if let Some((idx, next_char, is_boss, boss_cnt, is_ending)) = next_action {
            self.audio.stop_music();
            if is_ending {
                let hero_id = self.player_char_id();
                let boss_entry_id = boss
                    .map(|b| {
                        self.reg.chars[b]
                            .id
                            .strip_prefix("umf:")
                            .unwrap_or(&self.reg.chars[b].id)
                            .to_string()
                    })
                    .unwrap_or_default();
                self.boss_progression.on_clear(&hero_id, &boss_entry_id);
                if self.start_route_storyboard_slot(idx, ArcadeAfterStoryboard::Ending) {
                    return true;
                }
                self.screen = Screen::Cutscene {
                    kind: 5,
                    page: 0,
                    t: 0.0,
                };
                return true;
            }
            self.sel.1 = next_char;
            self.leaves_the_ground();
            self.sel.2 = self.arcade_stage_for(idx, next_char, is_boss, boss_cnt);
            if let Some(t) = self.team.as_mut() {
                t.members[1] = vec![next_char];
            }
            let after = ArcadeAfterStoryboard::Fight {
                index: idx,
                is_boss,
                boss_count: boss_cnt,
            };
            if self.start_route_storyboard_slot(idx, after) {
                return true;
            }
            self.continue_arcade_fight(idx, is_boss, boss_cnt);
            return true;
        }
        let final_slot = self.arcade.as_ref().map(|run| run.ladder.len());
        if let Some(slot) = final_slot {
            let after = ArcadeAfterStoryboard::Results { winner, cur };
            if self.start_route_storyboard_slot(slot, after) {
                return true;
            }
        }
        false
    }
}
