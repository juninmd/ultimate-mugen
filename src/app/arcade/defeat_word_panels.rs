use super::{Card, AUTO};
use crate::app::{alpha, App};
use crate::gfx::*;
use crate::i18n::{fill, tr3};
use crate::ui::*;

impl App {
    pub(super) fn defeat_word_quote(&self, card: &Card, x: f32, accent: Color) {
        let (y, w, h) = (164.0, 790.0, 284.0);
        let blood = Color::new(0.85, 0.20, 0.24, 1.0);
        self.ui
            .rect(x + 6.0, y + 6.0, w, h, Color::new(0.0, 0.0, 0.0, 0.32));
        self.ui
            .rect(x, y, w, h, Color::new(0.10, 0.045, 0.055, 0.95));
        self.ui.rect(x, y, 5.0, h, blood);
        self.ui.rect_lines(x, y, w, h, 1.5, alpha(blood, 0.42));
        self.ui.text_bold(
            "\"",
            x + 24.0,
            y + 24.0,
            92.0,
            alpha(blood, 0.22),
            Color::new(0.0, 0.0, 0.0, 0.0),
            Align::Left,
        );
        let size = if card.line.chars().count() > 132 {
            26.0
        } else {
            29.0
        };
        let rows =
            crate::profile::wrap(&card.line, 684.0, |line| self.ui.measure(line, size, false));
        for (n, row) in rows.iter().take(5).enumerate() {
            self.ui.text(
                row,
                x + 46.0,
                y + 46.0 + n as f32 * 36.0,
                size,
                Color::new(0.96, 0.90, 0.88, 1.0),
                Align::Left,
                false,
            );
        }
        let sign = format!("— {}", card.hero_name);
        self.ui.text_bold(
            &sign,
            x + w - 24.0,
            y + h - 42.0,
            22.0,
            alpha(accent, 0.95),
            BLACK,
            Align::Right,
        );
    }

    pub(super) fn defeat_word_reply(&mut self, card: &Card, x: f32, foe_col: Color) {
        let (y, w, h) = (464.0, 790.0, 138.0);
        self.ui
            .rect(x, y, w, h, Color::new(0.06, 0.035, 0.045, 0.9));
        self.ui.rect(x, y, w, 2.0, alpha(foe_col, 0.45));
        self.face_tile(card.foe, x + 18.0, y + 24.0, 86.0, 0.92);
        self.ui
            .rect_lines(x + 18.0, y + 24.0, 86.0, 86.0, 2.0, alpha(foe_col, 0.82));
        let label = fill(
            tr3("RESPOSTA DE {foe}", "{foe}'S REPLY", "RESPUESTA DE {foe}"),
            &[("foe", &card.foe_name.to_uppercase())],
        );
        let label = self.fit_label(&label, 15.0, 640.0);
        self.ui.text_bold(
            &label,
            x + 124.0,
            y + 22.0,
            15.0,
            foe_col,
            BLACK,
            Align::Left,
        );
        let rows = crate::profile::wrap(&card.reply, 640.0, |line| {
            self.ui.measure(line, 21.0, false)
        });
        for (n, row) in rows.iter().take(3).enumerate() {
            self.ui.text(
                row,
                x + 124.0,
                y + 48.0 + n as f32 * 27.0,
                21.0,
                Color::new(0.90, 0.86, 0.84, 1.0),
                Align::Left,
                false,
            );
        }
    }

    pub(super) fn defeat_word_footer(&self, x: f32, accent: Color, t: f32) {
        let hint = tr3(
            "ENTER/A continuar · START/ESC pular",
            "ENTER/A continue · START/ESC skip",
            "ENTER/A continuar · START/ESC saltar",
        );
        self.ui
            .text(hint, x, 624.0, 15.0, alpha(WHITE, 0.55), Align::Left, false);
        self.ui.rect(x, 654.0, 790.0, 4.0, alpha(WHITE, 0.10));
        let progress = (t / AUTO).clamp(0.0, 1.0);
        let blood = Color::new(0.90, 0.26, 0.30, 1.0);
        self.ui
            .rect(x, 654.0, 790.0 * progress, 4.0, alpha(blood, 0.9));
        let _ = accent;
    }
}
