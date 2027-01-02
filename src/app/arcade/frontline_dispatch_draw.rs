use super::Card;
use crate::app::{alpha, App};
use crate::gfx::*;
use crate::i18n::{fill, tr3};
use crate::ui::*;

impl App {
    pub(super) fn draw_frontline_dispatch(&mut self, card: &Card, t: f32) {
        let calm = crate::tweaks::current().reduce_motion;
        let enter = if calm { 1.0 } else { (t / 0.32).clamp(0.0, 1.0) };
        let slide = (1.0 - enter) * 26.0;
        let accent = card.hero_color;
        let foe_col = card.foe_color;
        self.dispatch_backdrop(accent, foe_col);
        self.dispatch_target(card, slide, enter);
        let x = 430.0 + slide;
        self.dispatch_header(card, x, accent);
        self.dispatch_order(card, x, accent);
        self.dispatch_threat(card, x, foe_col);
        self.dispatch_footer(x, accent, t);
    }

    fn dispatch_backdrop(&self, accent: Color, foe_col: Color) {
        self.ui.gradient_v(
            0.0,
            0.0,
            VW,
            VH,
            Color::new(0.03, 0.06, 0.08, 1.0),
            Color::new(0.01, 0.02, 0.03, 1.0),
        );
        self.ui.quad(
            [
                vec2(0.0, 0.0),
                vec2(500.0, 0.0),
                vec2(360.0, VH),
                vec2(0.0, VH),
            ],
            alpha(accent, 0.10),
        );
        self.ui.quad(
            [
                vec2(1040.0, 0.0),
                vec2(VW, 0.0),
                vec2(VW, VH),
                vec2(900.0, VH),
            ],
            alpha(foe_col, 0.07),
        );
        self.ui.rect(0.0, 0.0, VW, 6.0, alpha(accent, 0.92));
        self.ui.rect(0.0, VH - 6.0, VW, 6.0, alpha(foe_col, 0.7));
        if !crate::tweaks::current().reduce_motion {
            self.ui.motes(40, 0.9);
        }
    }

    fn dispatch_target(&mut self, card: &Card, slide: f32, enter: f32) {
        let hx = 64.0 - (26.0 - slide) * 0.5;
        self.ui.rect(hx + 5.0, 121.0, 316.0, 388.0, Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.rect(hx, 116.0, 316.0, 388.0, Color::new(0.04, 0.06, 0.09, 0.96));
        self.ui.rect_lines(hx, 116.0, 316.0, 388.0, 2.0, alpha(card.foe_color, 0.9));
        self.ui.rect(hx, 116.0, 316.0, 5.0, card.foe_color);
        self.ui.text(
            tr3("ALVO", "TARGET", "OBJETIVO"),
            hx + 16.0,
            148.0,
            16.0,
            alpha(card.foe_color, 0.95),
            Align::Left,
            true,
        );
        self.face_tile(card.foe, hx + 14.0, 168.0, 270.0, enter);
        self.ui.rect_lines(hx + 14.0, 168.0, 270.0, 270.0, 2.0, alpha(card.foe_color, 0.55));
        let name = card.foe_name.to_uppercase();
        let size = self.fit_size(&name, 24.0, 16.0, 280.0);
        self.ui.text_bold(&name, hx + 16.0, 472.0, size, WHITE, BLACK, Align::Left);
        self.ui.rect(hx + 16.0, 492.0, 284.0, 2.0, alpha(card.foe_color, 0.45));
    }

    fn dispatch_header(&self, card: &Card, x: f32, accent: Color) {
        let kicker = tr3("DESPACHO DE FRENTE", "FRONTLINE DISPATCH", "DESPACHO DE FRENTE");
        let size = self.fit_size(kicker, 36.0, 24.0, 560.0);
        self.ui.text_bold(kicker, x, 84.0, size, alpha(accent, 0.98), BLACK, Align::Left);
        let after = fill(
            tr3(
                "Setor {n} / {total}  —  avance para o próximo confronto",
                "Sector {n} / {total}  —  move to the next confrontation",
                "Sector {n} / {total}  —  avanza al próximo enfrentamiento",
            ),
            &[
                ("n", &format!("{:02}", card.index + 1)),
                ("total", &format!("{:02}", card.total)),
            ],
        );
        let label = self.fit_label(&after, 19.0, 640.0);
        self.ui.text(&label, x, 126.0, 19.0, alpha(WHITE, 0.82), Align::Left, false);
        let rung = format!(
            "{} {:02} / {:02}",
            tr3("MISSÃO", "MISSION", "MISIÓN"),
            card.index + 1,
            card.total
        );
        self.ui.text(&rung, 1200.0, 92.0, 18.0, alpha(WHITE, 0.72), Align::Right, true);
    }
}
