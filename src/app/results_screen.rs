use super::*;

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
        if self.mode == Mode::BossRush && self.replaying.take().is_some() {
            self.boss_rush_quit();
            return;
        }
        // boss rush: win advances, loss ends the gauntlet
        if self.mode == Mode::BossRush && self.replaying.is_none() {
            if winner == 0 { self.boss_rush_win(); } else { self.boss_rush_loss(); }
            return;
        }
        if self.mode == Mode::League && self.replaying.take().is_some() {
            self.league_return();
            return;
        }
        if self.mode == Mode::League && self.replaying.is_none() {
            self.league_record(winner);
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
            if self.start_defeat_word(winner, cur) {
                return;
            }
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
            self.arcade_record_bout(true);
            self.nemesis_cuts_in();
            if self.start_victory_word(cur) {
                return;
            }
            if self.arcade_progress_after_win(winner, cur) {
                return;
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
        self.results_mastery_draw(winner);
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
