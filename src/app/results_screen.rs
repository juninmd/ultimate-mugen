use super::*;
use crate::app::arcade::storyboard::After as ArcadeAfterStoryboard;

impl App {
    pub(super) async fn results(&mut self) {
        let Screen::Results { winner, mut cur } = self.screen else {
            return;
        };
        if self.nemesis_settles(winner) {
            return;
        }
        let advances = arcade_auto_advance(self.mode, winner, self.replaying.is_some());
        let page = self.mode.told_as_a_comic() && !advances;
        if let Some(s) = self.session.as_mut().filter(|_| !page) {
            s.draw(&mut self.g, &self.ui);
        }
        if self.mode == Mode::Survival && self.replaying.take().is_some() {
            self.survival_over(1, false);
            return;
        }
        // survival: win advances to the next opponent, loss ends the run
        if matches!(
            self.mode,
            Mode::Survival | Mode::Story | Mode::Tower | Mode::Tournament
        ) && self.replaying.is_none()
        {
            if winner == 0 {
                self.run_win();
                return;
            }
            self.run_loss();
            return;
        }
        if self.mode == Mode::Arcade && winner != 0 && self.replaying.is_none() {
            self.arcade_record_bout(false);
        }
        // arcade progression
        if advances && self.wakes_up() {
            return;
        }
        if !advances && self.mode == Mode::Arcade && self.replaying.is_none() {
            let idx = self.arcade.as_ref().map(|r| r.index).unwrap_or(0);
            if self.start_rival_after(
                idx,
                false,
                crate::app::arcade::rivalry::RivalNext::Results { winner, cur },
            ) {
                return;
            }
        }
        if advances {
            let boss = self.boss_idx();
            self.arcade_record_bout(true);
            self.nemesis_cuts_in();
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
                    } else if !self.ending_shown
                        && boss.is_some_and(|b| run.ladder.last() == Some(&b))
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
                        return;
                    }
                    self.screen = Screen::Cutscene {
                        kind: 5,
                        page: 0,
                        t: 0.0,
                    };
                    return;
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
                    return;
                }
                self.continue_arcade_fight(idx, is_boss, boss_cnt);
                return;
            }
            let final_slot = self.arcade.as_ref().map(|run| run.ladder.len());
            if let Some(slot) = final_slot {
                let after = ArcadeAfterStoryboard::Results { winner, cur };
                if self.start_route_storyboard_slot(slot, after) {
                    return;
                }
            }
        }
        let w = if winner == 0 { self.sel.0 } else { self.sel.1 };
        let e = &self.reg.chars[w];
        let accent = alpha(rgb(e.color), 1.0);
        let done = self.mode == Mode::Arcade
            && self
                .arcade
                .as_ref()
                .is_some_and(|run| run.index >= run.ladder.len());
        let title = self.results_title(winner, w, done);
        if page {
            self.results_page(winner, w, &title, accent);
        } else {
            self.results_hall(winner, w, &title, accent);
        }
        self.results_record_settle(winner);
        self.time_attack_record(winner);
        self.draw_results_stats();
        self.results_record_draw();
        self.draw_bout_reward();
        self.time_attack_results_draw();
        let can_replay = self.last_fight.is_some();
        let rematch = if self.ghost.is_some() {
            crate::i18n::t("ghost.spar_again")
        } else {
            crate::i18n::t("results.rematch")
        };
        let items: Vec<&str> = if can_replay {
            vec![
                rematch,
                crate::i18n::t("results.replay"),
                crate::i18n::t("results.characters"),
                crate::i18n::t("results.menu"),
            ]
        } else {
            vec![
                rematch,
                crate::i18n::t("results.characters"),
                crate::i18n::t("results.menu"),
            ]
        };
        let nitems = items.len();
        if self.c.pressed(nav::RIGHT) {
            cur = (cur + 1) % nitems;
        }
        if self.c.pressed(nav::LEFT) {
            cur = (cur + nitems - 1) % nitems;
        }
        let mut ok = self.c.pressed(nav::OK | nav::START);
        if !self.difficulty_offer() {
            self.results_progress(winner);
        }
        let (picked, clicked) = self.results_buttons(&items, cur);
        self.results_share_chip();
        cur = picked;
        ok = ok || clicked;
        self.screen = Screen::Results { winner, cur };
        if ok {
            self.audio.stop_music();
            if done {
                self.screen = self.arcade_return_to_select();
                return;
            }
            // with a replay available the menu is Revanche / Replay / Personagens / Menu; without it Revanche / Personagens / Menu
            let choice = if can_replay {
                cur
            } else if cur >= 1 {
                cur + 1
            } else {
                0
            };
            if self.online_after_fight(choice == 3) {
                return;
            }
            match choice {
                0 => {
                    self.replaying = None;
                    if let Some(run) = self.arcade.as_mut() {
                        run.index = run.index.min(run.ladder.len().saturating_sub(1));
                    }
                    self.reset_team();
                    if self.rises_again(winner) {
                        return;
                    }
                    self.start_fight().await;
                }
                1 => {
                    self.start_replay().await;
                }
                2 => {
                    self.replaying = None;
                    self.ghost = None;
                    self.session = None;
                    self.team = None;
                    self.team_pick.clear();
                    if self.mode == Mode::Arcade
                        && self.arcade_show_chronicle(
                            crate::app::arcade::chronicle::ChronicleNext::Select,
                        )
                    {
                        return;
                    }
                    if self.mode == Mode::Arcade {
                        self.arcade_end_run();
                    }
                    self.screen = Screen::Select {
                        cur: [self.sel.0, self.sel.1],
                        picking: 0,
                        picked: [None, None],
                    };
                }
                _ => {
                    self.replaying = None;
                    self.ghost = None;
                    self.session = None;
                    self.team = None;
                    if self.mode == Mode::Arcade
                        && self.arcade_show_chronicle(
                            crate::app::arcade::chronicle::ChronicleNext::Menu,
                        )
                    {
                        return;
                    }
                    if self.mode == Mode::Arcade {
                        self.arcade_end_run();
                    }
                    self.screen = Screen::Menu {
                        cur: menu_return::slot(),
                    };
                }
            }
        }
    }
}

fn arcade_auto_advance(mode: Mode, winner: usize, replaying: bool) -> bool {
    mode == Mode::Arcade && winner == 0 && !replaying
}

#[cfg(test)]
mod tests {
    use super::arcade_auto_advance;
    use crate::app::Mode;

    #[test]
    fn arcade_replays_do_not_advance_the_ladder() {
        assert!(arcade_auto_advance(Mode::Arcade, 0, false));
        assert!(!arcade_auto_advance(Mode::Arcade, 0, true));
        assert!(!arcade_auto_advance(Mode::Arcade, 1, false));
        assert!(!arcade_auto_advance(Mode::Story, 0, false));
    }
}
