use super::menu_icons::ICON_OF;
use super::*;

const MENU_SPAN: f32 = 456.0;
const MENU_FOCUS_H: f32 = 70.0;
pub(super) const QUIT_DESC: &str = if cfg!(target_arch = "wasm32") { "desc.quit_web" } else { "desc.quit" };

impl App {
    pub(super) fn menu(&mut self) {
        if matches!(self.screen, Screen::StoryCheckpoint { .. }) {
            self.story_checkpoint_menu();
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
        if self.c.pressed(nav::LEFT) && cur_v <= 4 {
            self.ai_level = (self.ai_level - 1).max(1);
        }
        if self.c.pressed(nav::RIGHT) && cur_v <= 4 {
            self.ai_level = (self.ai_level + 1).min(8);
        }
        let mut chosen = if self.c.pressed(nav::OK | nav::START) {
            Some(cur_v)
        } else {
            None
        };
        self.menu_focus.settle(cur_v, get_frame_time());
        self.menu_backdrop(cur_v);
        let ui = &self.ui;
        let accent = crate::menu_art::accent_of(cur_v);
        self.menu_chrome(accent);
        let n = MENU.len();
        let small = (MENU_SPAN - MENU_FOCUS_H) / (n - 1).max(1) as f32;
        let mut row_y = 196.0;
        for (i, (key, hint)) in MENU.iter().enumerate() {
            let lit = self.menu_focus.level(i);
            let step = menu_focus::mix(small, MENU_FOCUS_H, lit);
            let story_off = i == 0 && !self.story_enabled();
            let label = if story_off {
                format!("{} [{}]", self.menu_text(key), crate::i18n::tr3("OFF", "OFF", "OFF"))
            } else {
                self.menu_text(key)
            };
            let k_in = ((self.screen_t - 0.05 - i as f32 * 0.04) / 0.28).clamp(0.0, 1.0);
            let k_in = 1.0 - (1.0 - k_in).powi(3);
            let (x, y, w, h) = (40.0 - (1.0 - k_in) * 120.0, row_y, 520.0, step - 4.0);
            row_y += step;
            if self.hover_rect(x, y, w, h) && (mouse_delta_position().length() > 0.0) {
                if cur_v != i {
                    self.audio.sfx("select");
                }
                cur_v = i;
            }
            if self.clicked_rect(x, y, w, h) {
                cur_v = i;
                chosen = Some(i);
            }
            let off = 22.0 * lit;
            let pulse = 0.8 + 0.2 * (ui.t * 5.0).sin();
            if lit < 0.995 {
                ui.quad(
                    [vec2(x + off + 18.0, y), vec2(x + off + w - 80.0, y), vec2(x + off + w - 98.0, y + h), vec2(x + off, y + h)],
                    Color::new(1.0, 1.0, 1.0, 0.07 * k_in * (1.0 - lit)),
                );
            }
            if lit > 0.005 {
                let reach = menu_focus::mix(w - 80.0, w, lit);
                ui.quad(
                    [vec2(x + off + 12.0, y - 6.0), vec2(x + off + reach + 8.0, y - 6.0), vec2(x + off + reach - 14.0, y + h + 6.0), vec2(x + off - 8.0, y + h + 6.0)],
                    Color::new(accent.r, accent.g, accent.b, 0.16 * pulse * k_in * lit),
                );
                ui.quad(
                    [vec2(x + off + 18.0, y), vec2(x + off + reach, y), vec2(x + off + reach - 18.0, y + h), vec2(x + off, y + h)],
                    Color::new(accent.r * pulse, accent.g * pulse, accent.b * pulse, 0.92 * k_in * lit),
                );
                let gloss = [vec2(x + off + 18.0, y + 2.0), vec2(x + off + reach - 2.0, y + 2.0), vec2(x + off + reach - 9.0, y + h * 0.45), vec2(x + off + 9.0, y + h * 0.45)].map(|q| vec2(ui.x(q.x), ui.y(q.y)));
                crate::poly::grad_v(&gloss, Color::new(1.0, 1.0, 1.0, 0.32 * k_in * lit), Color::new(1.0, 1.0, 1.0, 0.0));
                self.menu_epic_sweep(x + off, y, reach, h, k_in * lit);
                ui.quad(
                    [vec2(x + off - 14.0, y), vec2(x + off - 4.0, y), vec2(x + off - 18.0, y + h), vec2(x + off - 28.0, y + h)],
                    Color::new(1.0, 1.0, 1.0, k_in * lit),
                );
            }
            let (light, ink) = (Color::new(1.0, 1.0, 1.0, 0.82 * k_in), hex("#12051f"));
            let label_color = Color::new(
                menu_focus::mix(light.r, ink.r, lit),
                menu_focus::mix(light.g, ink.g, lit),
                menu_focus::mix(light.b, ink.b, lit),
                menu_focus::mix(light.a, k_in, lit),
            );
            let base = y + menu_focus::mix(h * 0.72, h * 0.56, lit);
            self.menu_icon(ICON_OF[i], x + off + 38.0, y + h * 0.5, label_color);
            ui.text(&label, x + off + 70.0, base, menu_focus::mix(22.0, 32.0, lit), label_color, Align::Left, true);
            if lit > 0.5 {
                let fade = Color { a: (lit - 0.5) * 2.0 * k_in * 0.85, ..ink };
                let line = self.fit_line(crate::i18n::t(hint), 14.0, w - 120.0);
                ui.text(&line, x + off + 72.0, base + 19.0, 14.0, fade, Align::Left, false);
            }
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
                5 => self.go(Screen::Mugen { view: 0, page: 0 }),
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
                _ if cfg!(target_arch = "wasm32") => self.screen = Screen::Title,
                _ => self.quit = true,
            }
        }
    }
}
