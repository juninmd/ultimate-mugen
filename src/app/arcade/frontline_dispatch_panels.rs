use super::Card;
use crate::app::{alpha, App};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;

impl App {
    pub(super) fn dispatch_order(&self, card: &Card, x: f32, accent: Color) {
        let y = 168.0;
        let w = 700.0;
        let h = 170.0;
        self.ui.rect(x + 4.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.30));
        self.ui.rect(x, y, w, h, Color::new(0.05, 0.07, 0.10, 0.94));
        self.ui.rect_lines(x, y, w, h, 2.0, alpha(accent, 0.55));
        self.ui.rect(x, y, 6.0, h, alpha(accent, 0.85));
        self.ui.text(
            tr3("ORDEM", "ORDERS", "ÓRDENES"),
            x + 24.0,
            y + 28.0,
            15.0,
            alpha(accent, 0.9),
            Align::Left,
            true,
        );
        let name = card.hero_name.to_uppercase();
        self.ui
            .text(&name, x + 24.0, y + 50.0, 18.0, alpha(WHITE, 0.7), Align::Left, false);
        self.ui.rect(x + 24.0, y + 74.0, w - 48.0, 1.0, alpha(accent, 0.25));
        let rows = crate::profile::wrap(&card.line, w - 56.0, |line| self.ui.measure(line, 24.0, false));
        for (n, row) in rows.iter().take(3).enumerate() {
            self.ui.text(row, x + 24.0, y + 88.0 + n as f32 * 30.0, 24.0, WHITE, Align::Left, false);
        }
    }

    pub(super) fn dispatch_threat(&mut self, card: &Card, x: f32, foe_col: Color) {
        let y = 364.0;
        let w = 700.0;
        let h = 118.0;
        self.ui.rect(x + 4.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.22));
        self.ui.rect(x, y, w, h, Color::new(0.07, 0.05, 0.06, 0.92));
        self.ui.rect_lines(x, y, w, h, 2.0, alpha(foe_col, 0.45));
        self.ui.rect(x, y, 6.0, h, alpha(foe_col, 0.75));
        self.ui.text(
            tr3("LEITURA DA FRENTE", "FRONTLINE READ", "LECTURA DEL FRENTE"),
            x + 24.0,
            y + 28.0,
            15.0,
            alpha(foe_col, 0.9),
            Align::Left,
            true,
        );
        self.ui.rect(x + 24.0, y + 48.0, w - 48.0, 1.0, alpha(foe_col, 0.2));
        let rows = crate::profile::wrap(&card.threat, w - 56.0, |line| self.ui.measure(line, 21.0, false));
        for (n, row) in rows.iter().take(2).enumerate() {
            self.ui.text(
                row,
                x + 24.0,
                y + 60.0 + n as f32 * 26.0,
                21.0,
                alpha(WHITE, 0.9),
                Align::Left,
                false,
            );
        }
        let remain = card.total.saturating_sub(card.index + 1);
        let tag = if remain <= 1 {
            tr3("RISCO MÁXIMO", "MAX RISK", "RIESGO MÁXIMO")
        } else {
            tr3("ALVO NA MIRA", "TARGET LOCKED", "OBJETIVO FIJADO")
        };
        self.ui
            .text_bold(tag, x + w - 18.0, y + h - 28.0, 15.0, alpha(foe_col, 0.85), BLACK, Align::Right);
    }

    pub(super) fn dispatch_footer(&self, x: f32, accent: Color, t: f32) {
        let hint = tr3(
            "ENTER/ESPAÇO: avançar  ·  a linha não espera",
            "ENTER/SPACE: advance  ·  the line won't wait",
            "ENTER/ESPACIO: avanzar  ·  la línea no espera",
        );
        let pulse = 0.65 + ((t * 2.4).sin() * 0.18).abs();
        self.ui
            .text(hint, x, 632.0, 16.0, alpha(WHITE, 0.55 * pulse + 0.2), Align::Left, false);
        self.ui.rect(x, 660.0, 780.0, 2.0, alpha(accent, 0.2));
        self.ui.text(
            tr3("RUMO AO PRÓXIMO CONFRONTO", "ONWARD TO THE NEXT FIGHT", "RUMBO AL PRÓXIMO COMBATE"),
            1210.0,
            638.0,
            14.0,
            alpha(accent, 0.55),
            Align::Right,
            false,
        );
    }
}
