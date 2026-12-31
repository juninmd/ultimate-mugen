use super::*;

mod action_icons;
mod binding;
mod confirm;
mod confirm_draw;
#[cfg(test)]
mod confirm_tests;
mod draw_chrome;
mod draw_list;
mod draw_slots;
mod glide;
mod input;
mod input_fit;
pub(super) mod labels;
pub(super) use move_list::accent;
pub(super) use preview::frame_line;
mod layout;
mod match_card;
mod move_heading;
mod move_input;
mod move_list;
mod move_row;
mod preview;
mod rows;
mod rows_geom;
mod skin;
mod state;

use draw_slots::SlotCard;
use input::Outcome;
use layout::Layout;
pub(super) use state::PauseState;
use state::{Action, Tab};

impl App {
    pub(super) async fn pause_menu(&mut self, accept_nav: bool) {
        self.pause.tick(get_frame_time());
        let ease = self.pause.ease();
        let def = self.session.as_ref().unwrap().commanded().def.clone();
        let (name, moves) = (def.display_name.clone(), &def.movelist[..]);
        let author = def.author.clone();
        let base = Layout::new(self.ui.s);
        let base = if self.pause.tab == Tab::Moves {
            base.with_preview()
        } else {
            base
        };
        let input_sections = ume_engine::move_order::organize(&def, moves);
        let input_menu = rows::MenuRows::new(&def, &base, &input_sections, self.pause.ai_open);
        let outcome = self.pause_input(&base, &name, &input_menu, accept_nav);
        let lay = base.shifted((1.0 - ease) * 22.0);
        let sections = ume_engine::move_order::organize(&def, moves);
        let menu = rows::MenuRows::new(&def, &lay, &sections, self.pause.ai_open);
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.02, 0.01, 0.06, 0.55 * ease),
        );
        self.pause_chrome(&lay, self.pause.tab, &name, &author, ease);
        let selected = menu.selected(&self.pause).map(|entry| entry.mv);
        let cards: [SlotCard; 4] = std::array::from_fn(|i| {
            let command = self.c.shortcuts.command(&name, i);
            let mv = command.and_then(|c| moves.iter().find(|m| m.command == c));
            SlotCard {
                mv,
                selected: self.pause.tab == Tab::Moves
                    && selected
                        .is_some_and(|s| self.c.shortcuts.slot_of(&name, &s.command) == Some(i)),
                bindable: self.pause.tab == Tab::Moves,
            }
        });
        if SlotCard::any_visible(&cards) {
            self.pause_slots(&lay, &cards, ease);
        } else if self.pause.tab == Tab::Game {
            self.pause_match_card(&lay, ease);
        }
        if self.pause.tab == Tab::Moves {
            let slot_of = |command: &str| self.c.shortcuts.slot_of(&name, command);
            self.pause_moves_list(&lay, &menu, &slot_of, ease);
            self.pause_move_preview(&lay, &def, selected, ease);
        } else {
            self.pause_actions_list(
                &lay,
                self.pause.tab.actions(self.mode == Mode::Training),
                ease,
            );
        }
        self.pause_footer(lay.footer, &lay, self.pause.tab, ease);
        if self.pause.confirm.is_some() {
            self.pause_confirm_draw(&lay, ease);
        }
        match outcome {
            Outcome::None => {}
            Outcome::Resume => self.session.as_mut().unwrap().paused = false,
            Outcome::Run(action) => self.pause_run(action).await,
        }
    }

    pub(crate) fn pause_set_ai(&mut self, focus: bool, open: bool) {
        self.pause.ai_focus = focus;
        self.pause.ai_open = open;
        self.pause.follow = true;
    }

    pub(crate) fn pause_preview(&mut self, tab: usize, cur: usize, binds: &[(usize, usize)]) {
        self.pause.clear_confirm();
        let def = self.session.as_ref().unwrap().commanded().def.clone();
        for (slot, mv) in binds {
            if let Some(m) = def.movelist.get(*mv) {
                binding::toggle(&mut self.c.shortcuts, &def.display_name, *slot, &m.command);
            }
        }
        self.pause.switch_tab(Tab::ALL[tab % 3]);
        self.pause.cur = cur;
        let sections = ume_engine::move_order::organize(&def, &def.movelist);
        let raw = def.movelist.get(cur);
        self.pause.ai_focus = false;
        self.pause.ai_open = false;
        if let Some(raw) = raw {
            if let Some(pos) = sections.physical.iter().position(|m| std::ptr::eq(*m, raw)) {
                self.pause.move_cur = pos;
            } else if let Some(pos) = sections.energy.iter().position(|m| std::ptr::eq(*m, raw)) {
                self.pause.move_cur = sections.physical.len() + pos;
            } else if let Some(pos) = sections.ai.iter().position(|m| std::ptr::eq(*m, raw)) {
                self.pause.ai_open = true;
                self.pause.move_cur = sections.physical.len() + sections.energy.len() + pos;
            } else {
                self.pause.move_cur = cur;
            }
        } else {
            self.pause.move_cur = cur;
        }
    }

    pub(crate) fn pause_preview_confirm(&mut self, tab: usize, cur: usize, yes: bool) {
        self.pause_preview(tab, cur, &[]);
        let actions = Tab::ALL[tab % 3].actions(self.mode == Mode::Training);
        let act = actions.get(cur).copied().unwrap_or(Action::MainMenu);
        self.pause.arm_confirm(act);
        self.pause.confirm_yes = yes;
    }

    pub(crate) fn reset_training_stats(&mut self) {
        if let Some(s) = self.session.as_mut() {
            s.hud.reset_training_stats();
        }
        self.pause.toast = Some((
            crate::i18n::tr3(
                "Estatísticas do treino zeradas",
                "Training stats reset",
                "Estadísticas de entrenamiento borradas",
            )
            .to_string(),
            2.0,
        ));
    }

    pub(crate) fn training_save_state(&mut self) {
        let ok = self
            .session
            .as_mut()
            .is_some_and(|s| s.save_training_snapshot());
        self.pause.toast = Some((
            if ok {
                crate::i18n::tr3(
                    "Estado do treino salvo",
                    "Training state saved",
                    "Estado de entrenamiento guardado",
                )
            } else {
                crate::i18n::tr3(
                    "Não foi possível salvar o estado",
                    "Could not save state",
                    "No se pudo guardar el estado",
                )
            }
            .to_string(),
            2.0,
        ));
    }

    pub(crate) fn training_load_state(&mut self) {
        let ok = self
            .session
            .as_mut()
            .is_some_and(|s| s.load_training_snapshot());
        if ok {
            if let Some(s) = self.session.as_mut() {
                s.paused = false;
            }
        }
        self.pause.toast = Some((
            if ok {
                crate::i18n::tr3(
                    "Estado do treino carregado",
                    "Training state loaded",
                    "Estado de entrenamiento cargado",
                )
            } else {
                crate::i18n::tr3(
                    "Nenhum estado salvo ainda",
                    "No saved state yet",
                    "Aún no hay estado guardado",
                )
            }
            .to_string(),
            2.0,
        ));
    }

    pub(crate) fn set_input_history(&mut self, on: bool) {
        self.settings.input_history = on;
        self.settings.save();
        if let Some(s) = self.session.as_mut() {
            s.hud.show_inputs = on;
        }
    }

    async fn pause_run(&mut self, action: Action) {
        match action {
            Action::Continue => self.session.as_mut().unwrap().paused = false,
            Action::Dummy => {
                self.dummy_plan = self.dummy_plan.next();
                if let Some(s) = self.session.as_mut() {
                    s.set_dummy_plan(self.dummy_plan);
                }
            }
            Action::InfiniteTraining => {
                self.training_infinite = !self.training_infinite;
                if let Some(s) = self.session.as_mut() {
                    s.set_training_infinite(self.training_infinite);
                }
            }
            Action::TrainingSpeed => self.cycle_training_speed(),
            Action::ResetPositions => {
                if let Some(s) = self.session.as_mut() {
                    s.training_reset();
                    s.paused = false;
                }
            }
            Action::SaveState => self.training_save_state(),
            Action::LoadState => self.training_load_state(),
            Action::ResetStats => self.reset_training_stats(),
            Action::FrameStep => self.training_step_frame(),
            Action::Tutorial => {
                self.tutorial = if self.tutorial.is_some() {
                    None
                } else {
                    Some(crate::tutorial::Tracker::new())
                };
                self.session.as_mut().unwrap().paused = false;
            }
            Action::Hitboxes => {
                let s = self.session.as_mut().unwrap();
                s.r.debug = !s.r.debug;
                self.debug_boxes = s.r.debug;
                crate::hud::debug_panel::set(s.r.debug);
            }
            Action::InputHistory => self.set_input_history(!self.settings.input_history),
            Action::Restart => {
                self.reset_team();
                self.start_fight().await;
            }
            Action::Change => {
                self.audio.stop_music();
                self.session = None;
                self.ghost = None;
                self.team = None;
                self.team_pick.clear();
                if self.mode == Mode::Arcade {
                    self.arcade_end_run();
                }
                self.screen = Screen::Select {
                    cur: [self.sel.0, self.sel.1],
                    picking: 0,
                    picked: [None, None],
                };
            }
            Action::Settings => {
                self.screen = Screen::Settings {
                    tab: 0,
                    cur: 0,
                    from_fight: true,
                }
            }
            Action::MainMenu => {
                self.audio.stop_music();
                self.session = None;
                self.ghost = None;
                self.team = None;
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
