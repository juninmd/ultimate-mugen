use super::*;

pub(super) const QUIT_DESC: &str = if cfg!(target_arch = "wasm32") { "desc.quit_web" } else { "desc.quit" };

impl App {
    pub(super) fn menu(&mut self) {
        if matches!(self.screen, Screen::StoryCheckpoint { .. }) {
            self.story_checkpoint_menu();
            return;
        }
        if matches!(self.screen, Screen::StoryCodex { .. }) {
            self.story_codex_screen();
            return;
        }
        let Screen::Menu { cur } = &mut self.screen else {
            return;
        };
        let mut cur_v = *cur;
        if self.c.pressed(nav::DOWN) {
            cur_v = (cur_v + 1) % MENU.len();
            self.audio.sfx("select");
        }
        if self.c.pressed(nav::UP) {
            cur_v = (cur_v + MENU.len() - 1) % MENU.len();
            self.audio.sfx("select");
        }
        if self.c.pressed(nav::RIGHT) {
            cur_v = menu_tiles::step_right(cur_v, MENU.len());
            self.audio.sfx("select");
        }
        if self.c.pressed(nav::LEFT) {
            if cur_v <= 4 {
                self.ai_level = menu_tiles::next_difficulty(self.ai_level);
            }
            cur_v = menu_tiles::step_left(cur_v);
            self.audio.sfx("select");
        }
        let mut chosen = if self.c.pressed(nav::OK | nav::START) {
            Some(cur_v)
        } else {
            None
        };
        self.menu_focus.settle(cur_v, get_frame_time());
        self.menu_backdrop(cur_v);
        let accent = crate::menu_art::accent_of(cur_v);
        self.menu_chrome(accent);
        let (pointed, clicked) = self.menu_tiles(cur_v);
        cur_v = pointed;
        if clicked {
            chosen = Some(cur_v);
        }
        if cur_v <= 4 {
            for i in 0..8 {
                let x = VW - crate::ui_tokens::MARGIN - 8.0 * 26.0 + 3.0 + i as f32 * 26.0;
                if self.clicked_rect(x, 82.0, 26.0, 36.0) {
                    self.ai_level = i + 1;
                }
            }
        }
        self.menu_info(cur_v, accent);
        if self.onboarding_menu() {
            self.start_quick_fight();
            return;
        }
        self.menu_epic_front(accent);
        self.screen = Screen::Menu { cur: cur_v };
        if self.c.pressed(nav::BACK) {
            self.audio.sfx("back");
            self.screen = Screen::Title;
        }
        if let Some(i) = chosen {
            super::menu_return::remember(i);
            let mode = [Mode::Story, Mode::Arcade, Mode::Survival, Mode::Cpu, Mode::Training];
            match i {
                0 if !self.story_enabled() => {
                    self.audio.sfx("cancel");
                    self.msg = crate::i18n::tr3(
                        "Modo História desativado (ative em Configurações ou story/campaign.toml)",
                        "Story mode disabled (enable in Settings or story/campaign.toml)",
                        "Modo Historia desactivado (actívalo en Ajustes o story/campaign.toml)",
                    )
                    .into();
                }
                0 if self.open_story_checkpoint() => {}
                10 => self.open_arena_setup(),
                3 if self.onboarding_active() => self.start_quick_fight(),
                0..=4 | 11 | 12 => {
                    self.set_mode(match i {
                        11 => Mode::Tower,
                        12 => Mode::Tournament,
                        _ => mode[i],
                    });
                    self.go(Screen::Select {
                        cur: [self.sel.0, self.sel.1],
                        picking: 0,
                        picked: [None, None],
                    });
                }
                5 => { super::mugen_roster::filter::reset(); self.go(Screen::Mugen { view: 0, page: 0 }) }
                6 => self.go(Screen::Market),
                7 => {
                    self.settings_back = None;
                    self.go(Screen::Settings {
                        tab: 0,
                        cur: 0,
                        from_fight: false,
                    })
                }
                8 => {
                    self.refresh_replays();
                    self.go(Screen::Replays { cur: 0 })
                }
                9 => self.open_player_card(),
                13 => self.open_online(),
                14 => self.open_character_sheets(),
                15 => self.open_boss_setup(),
                17 => {
                    self.set_mode(Mode::BossRush);
                    self.go(Screen::Select { cur: [self.sel.0, self.sel.1], picking: 0, picked: [None, None] });
                }
                18 => {
                    self.set_mode(Mode::League);
                    self.go(Screen::Select { cur: [self.sel.0, self.sel.1], picking: 0, picked: [None, None] });
                }
                super::arena3d::SLOT => self.open_arena3d(),
                _ if cfg!(target_arch = "wasm32") => self.screen = Screen::Title,
                _ => self.quit = true,
            }
        }
    }
}
