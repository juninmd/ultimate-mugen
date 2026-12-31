use super::controls_guide::{self, RowKind};
use super::*;
use crate::controls::{face, Glyphs, PAUSE_LABEL};
use crate::gamepad::PadKind;
use ume_engine::input::k;

impl App {
    pub(super) fn controls_screen(&mut self) {
        if self.key_edit.is_some() {
            self.key_editor();
            return;
        }
        crate::screen_art::ScreenArt::Workshop.background(&self.ui);
        self.ui
            .adapted_header(crate::i18n::t("controls.title"), "", VW);
        let move_keys_text = {
            let slots = self.c.keys.slots[0];
            let id = |i: usize| crate::keybinds::id(slots[i]).unwrap_or("?");
            crate::keybinds::move_keys([id(0), id(1), id(2), id(3)])
        };
        let touch = self.c.touch.enabled;
        let mut cols = vec![
            Glyphs::Keyboard,
            Glyphs::Pad(PadKind::Xbox),
            Glyphs::Pad(PadKind::PlayStation),
        ];
        if touch {
            cols.insert(0, Glyphs::Touch);
        } else {
            cols.push(Glyphs::Touch);
        }
        let head = |g: Glyphs| match g {
            Glyphs::Keyboard => crate::i18n::t("controls.keyboard"),
            Glyphs::Touch => crate::i18n::t("controls.touch"),
            Glyphs::Pad(p) => p.label(),
        };
        let rows = controls_guide::rows();
        let move_text = |g: Glyphs| match g {
            Glyphs::Keyboard => move_keys_text.clone(),
            Glyphs::Touch => {
                crate::i18n::tr3("Analógico esquerdo", "Left stick", "Stick izquierdo").to_string()
            }
            Glyphs::Pad(_) => crate::i18n::tr3(
                "Analógico ou direcional",
                "Stick or D-pad",
                "Stick o cruceta",
            )
            .to_string(),
        };
        let live = self.c.player_bits(0, false);
        let pause_hot = is_key_down(KeyCode::Escape)
            || is_key_down(KeyCode::P)
            || self.c.touch.nav & nav::START != 0;
        let xs = [60.0, 260.0, 470.0, 700.0, 960.0];
        let top = 140.0;
        self.ui.adapted_glass(
            36.0,
            top - 36.0,
            1208.0,
            484.0,
            crate::tweaks::accent(0.8),
            1.0,
        );
        for (j, g) in cols.iter().enumerate() {
            let on = matches!((self.c.glyphs, g), (a, b) if a == *b);
            self.ui.text(
                head(*g),
                xs[j + 1],
                top,
                24.0,
                if on { hex("#ffcc33") } else { hex("#22e8ff") },
                Align::Left,
                true,
            );
        }
        self.ui.rect(
            50.0,
            top + 14.0,
            1180.0,
            2.0,
            Color::new(1.0, 1.0, 1.0, 0.18),
        );
        let mut y = 160.0;
        for (i, row) in rows.iter().enumerate() {
            let h = row.height;
            let body_h = h - 4.0;
            self.ui.adapted_row(50.0, y, 1180.0, body_h, i % 2 == 0);
            let row_live = match row.kind {
                RowKind::Pause => pause_hot,
                _ => cols.iter().any(|g| controls_guide::row_hot(row, *g, live)),
            };
            if row_live {
                let pulse = 0.55 + 0.45 * (self.ui.t * 6.0).sin();
                self.ui.rect(50.0, y, 4.0, body_h, hex("#ffcc33"));
                self.ui.rect_lines(
                    50.0,
                    y,
                    1180.0,
                    body_h,
                    1.5,
                    alpha(hex("#ffcc33"), 0.25 + 0.25 * pulse),
                );
            }
            let size = self.fit_size(row.label, 20.0, 13.0, xs[1] - xs[0] - 14.0);
            let base = y + body_h * 0.72;
            self.ui.text(
                row.label,
                xs[0],
                base,
                size,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
            for (j, g) in cols.iter().enumerate() {
                let x = xs[j + 1];
                match row.kind {
                    RowKind::Move => {
                        let text = move_text(*g);
                        let max_w = xs.get(j + 2).copied().unwrap_or(1220.0) - x - 12.0;
                        let tsize = self.fit_size(&text, 19.0, 12.0, max_w);
                        let ink = if row_live { hex("#ffcc33") } else { WHITE };
                        self.ui.text(&text, x, base, tsize, ink, Align::Left, false);
                    }
                    RowKind::Pause => {
                        if *g == Glyphs::Keyboard {
                            let ink = if pause_hot { hex("#ffcc33") } else { WHITE };
                            self.ui
                                .text("Esc / P", x, base, 19.0, ink, Align::Left, false);
                        } else {
                            let f = if *g == Glyphs::Touch {
                                Face::chip(PAUSE_LABEL, hex("#ffb703"))
                            } else {
                                face(*g, &self.c.keys, k::D2)
                            };
                            controls_guide::draw_face(
                                &self.ui,
                                f,
                                x,
                                y + body_h,
                                28.0,
                                pause_hot && *g == Glyphs::Touch,
                            );
                        }
                    }
                    RowKind::Glyphs => {
                        let bits = controls_guide::visible_bits(*g, row.bits);
                        let captioned = !row.captions[0].is_empty();
                        let face_size = if captioned { 26.0 } else { 28.0 };
                        let baseline = y + body_h;
                        let mut cx = x;
                        for (n, b) in bits.iter().enumerate() {
                            if n > 0 {
                                cx += if row.sep.trim().is_empty() {
                                    8.0
                                } else {
                                    self.ui.text(
                                        row.sep,
                                        cx + 4.0,
                                        baseline - 8.0,
                                        22.0,
                                        hex("#a49cc0"),
                                        Align::Left,
                                        true,
                                    ) + 10.0
                                };
                            }
                            let f = face(*g, &self.c.keys, *b);
                            if captioned {
                                let cap = row.captions.get(n).copied().unwrap_or("");
                                let w = controls_guide::face_width(&self.ui, &f, face_size);
                                self.ui.text(
                                    cap,
                                    cx + w * 0.5,
                                    y + 13.0,
                                    10.0,
                                    hex("#c9c2e2"),
                                    Align::Center,
                                    false,
                                );
                            }
                            let hot = controls_guide::cell_hot(*g, *b, live);
                            cx += controls_guide::draw_face(
                                &self.ui, f, cx, baseline, face_size, hot,
                            );
                        }
                    }
                }
            }
            y += h;
        }
        let pads = self.c.pad_info.clone();
        let status = if pads.is_empty() {
            crate::i18n::t("controls.none").to_string()
        } else {
            format!(
                "{}: {}",
                crate::i18n::tr3("Conectado", "Connected", "Conectado"),
                pads.iter()
                    .map(|p| p.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let dot = if pads.is_empty() {
            hex("#6a6488")
        } else {
            hex("#7dffb0")
        };
        draw_circle(self.ui.x(68.0), self.ui.y(633.0), 6.0 * self.ui.s, dot);
        self.ui.text(
            &status,
            84.0,
            640.0,
            20.0,
            hex("#d8d0f0"),
            Align::Left,
            false,
        );
        let hint = crate::i18n::tr3(
            "Pressione os botões para testar",
            "Press buttons to test",
            "Pulsa botones para probar",
        );
        self.ui
            .text(hint, 390.0, 640.0, 18.0, hex("#22e8ff"), Align::Left, false);
        for (i, p) in pads.iter().enumerate() {
            if p.bits & ume_engine::input::k::A != 0 && self.c.pressed(nav::OK) {
                self.c.rumble(i, 0.8, 0.8, 300);
            }
        }
        if !touch {
            let hot = self.hover_rect(870.0, 604.0, 360.0, 54.0);
            self.slanted_button(
                (870.0, 604.0, 360.0, 54.0),
                crate::i18n::t("controls.customize"),
                hex("#ffcc33"),
                if hot { 1.0 } else { 0.4 },
            );
            if is_key_pressed(KeyCode::Tab) || self.clicked_rect(870.0, 604.0, 360.0, 54.0) {
                self.key_edit = Some(keyedit::KeyEdit {
                    slot: 0,
                    cur: 0,
                    waiting: false,
                    reset_armed: false,
                    msg: String::new(),
                });
            }
        }
        if self.c.pressed(nav::BACK) {
            self.screen = match self.settings_back.take() {
                Some((tab, from_fight)) => Screen::Settings {
                    tab,
                    cur: 1,
                    from_fight,
                },
                None => Screen::Menu { cur: 7 },
            };
        }
    }
}
