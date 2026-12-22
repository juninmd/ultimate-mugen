use super::*;
use crate::controls::{face, Glyphs};
use crate::gamepad::PadKind;
use ume_engine::input::k;

impl App {
    pub(super) fn controls_screen(&mut self) {
        if self.key_edit.is_some() {
            self.key_editor();
            return;
        }
        crate::screen_art::ScreenArt::Workshop.background(&self.ui);
        self.ui.adapted_header(crate::i18n::t("controls.title"), "", VW);
        let kl = |i: usize| crate::keybinds::id(self.c.keys.slots[0][i]).unwrap_or("?");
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
        let rows: [(&str, &[u32], &str); 8] = [
            (crate::i18n::t("controls.move"), &[], ""),
            (crate::i18n::t("controls.punch"), &[k::X, k::Y], " "),
            (crate::i18n::t("controls.kick"), &[k::A, k::B], " "),
            (crate::i18n::t("controls.special"), &[k::D2], ""),
            (crate::i18n::t("controls.super"), &[k::D2, k::W], "+"),
            (crate::i18n::t("controls.awaken"), &[k::T], ""),
            (crate::i18n::t("controls.pause"), &[k::S], ""),
            (crate::i18n::tr("Carregar / Rush", "Charge / Rush"), &[k::S], ""),
        ];
        let move_text = |g: Glyphs| match g {
            Glyphs::Keyboard => crate::keybinds::move_keys([kl(0), kl(1), kl(2), kl(3)]),
            Glyphs::Touch => crate::i18n::tr3("Analógico esquerdo", "Left stick", "Stick izquierdo").into(),
            Glyphs::Pad(_) => crate::i18n::tr3("Analógico ou direcional", "Stick or D-pad", "Stick o cruceta").into(),
        };
        let cell_text = |row: usize, g: Glyphs| match (row, g) {
            (0, g) => Some(move_text(g)),
            (6, Glyphs::Keyboard) => Some("Esc / P".to_string()),
            (6, Glyphs::Touch) => Some("II".to_string()),
            (7, Glyphs::Keyboard | Glyphs::Touch) => None,
            (7, Glyphs::Pad(_)) => None,
            _ => None,
        };
        let xs = [60.0, 260.0, 470.0, 700.0, 960.0];
        let (top, rh) = (140.0, 52.0);
        self.ui.adapted_glass(36.0, top - 36.0, 1208.0, 484.0, crate::tweaks::accent(0.8), 1.0);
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
        self.ui.rect(50.0, top + 14.0, 1180.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.18));
        for (i, (act, bits, sep)) in rows.iter().enumerate() {
            let y = top + 18.0 + i as f32 * rh;
            self.ui.adapted_row(50.0, y, 1180.0, rh - 8.0, i % 2 == 0);
            let size = self.fit_size(act, 24.0, 15.0, xs[1] - xs[0] - 14.0);
            self.ui.text(
                act,
                xs[0],
                y + 32.0,
                size,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
            for (j, g) in cols.iter().enumerate() {
                if let Some(text) = cell_text(i, *g) {
                    self.ui.text(
                        &text,
                        xs[j + 1],
                        y + 34.0,
                        20.0,
                        WHITE,
                        Align::Left,
                        false,
                    );
                    continue;
                }
                if i == 7 {
                    if let Glyphs::Pad(kind) = *g {
                        let label = if kind == PadKind::PlayStation { "R3" } else { "RS" };
                        self.ui.face(crate::ui::Face::chip(label, hex("#3b3552")), xs[j + 1], y + 44.0, 36.0);
                        continue;
                    }
                }
                let mut cx = xs[j + 1];
                let bits: &[u32] = if *g == Glyphs::Touch && bits.contains(&k::W) {
                    &[k::W]
                } else {
                    bits
                };
                for (n, b) in bits.iter().enumerate() {
                    if n > 0 {
                        cx += if sep.trim().is_empty() {
                            8.0
                        } else {
                            self.ui.text(
                                sep,
                                cx + 4.0,
                                y + 36.0,
                                24.0,
                                hex("#a49cc0"),
                                Align::Left,
                                true,
                            ) + 10.0
                        };
                    }
                    cx += self.ui.face(face(*g, &self.c.keys, *b), cx, y + 44.0, 36.0);
                }
            }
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
        let dot = if pads.is_empty() { hex("#6a6488") } else { hex("#7dffb0") };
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
        for (i, p) in pads.iter().enumerate() {
            if p.bits & ume_engine::input::k::A != 0 && self.c.pressed(nav::OK) {
                self.c.rumble(i, 0.8, 0.8, 300);
            }
        }
        if !touch {
            let hot = self.hover_rect(870.0, 604.0, 360.0, 54.0);
            self.slanted_button((870.0, 604.0, 360.0, 54.0), crate::i18n::t("controls.customize"), hex("#ffcc33"), if hot { 1.0 } else { 0.4 });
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