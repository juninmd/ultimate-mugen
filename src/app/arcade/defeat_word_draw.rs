use super::Card;
use crate::app::{alpha, App};
use crate::gfx::*;
use crate::i18n::{fill, tr3};
use crate::ui::*;

impl App {
    pub(super) fn draw_defeat_word(&mut self, card: &Card, t: f32) {
        let calm = crate::tweaks::current().reduce_motion;
        let enter = if calm {
            1.0
        } else {
            (t / 0.35).clamp(0.0, 1.0)
        };
        let slide = (1.0 - enter) * 28.0;
        let accent = card.hero_color;
        let foe_col = card.foe_color;
        self.defeat_word_backdrop(accent, foe_col);
        self.defeat_word_hero(card, slide, enter);
        let x = 420.0 + slide;
        self.defeat_word_header(card, x, accent);
        self.defeat_word_quote(card, x, accent);
        self.defeat_word_reply(card, x, foe_col);
        self.defeat_word_footer(x, accent, t);
    }

    fn defeat_word_backdrop(&self, accent: Color, foe_col: Color) {
        self.ui.gradient_v(
            0.0,
            0.0,
            VW,
            VH,
            Color::new(0.10, 0.03, 0.04, 1.0),
            Color::new(0.02, 0.01, 0.02, 1.0),
        );
        self.ui.quad(
            [
                vec2(0.0, 0.0),
                vec2(470.0, 0.0),
                vec2(350.0, VH),
                vec2(0.0, VH),
            ],
            alpha(accent, 0.10),
        );
        self.ui.quad(
            [
                vec2(1080.0, 0.0),
                vec2(VW, 0.0),
                vec2(VW, VH),
                vec2(930.0, VH),
            ],
            alpha(foe_col, 0.08),
        );
        let blood = Color::new(0.85, 0.18, 0.22, 1.0);
        self.ui.rect(0.0, 0.0, VW, 7.0, alpha(blood, 0.95));
        self.ui.rect(0.0, VH - 7.0, VW, 7.0, alpha(foe_col, 0.65));
        if !crate::tweaks::current().reduce_motion {
            self.ui.motes(54, 1.25);
        }
    }

    fn defeat_word_hero(&mut self, card: &Card, slide: f32, enter: f32) {
        let hx = 64.0 - (28.0 - slide) * 0.5;
        self.ui.rect(
            hx + 5.0,
            117.0,
            316.0,
            394.0,
            Color::new(0.0, 0.0, 0.0, 0.35),
        );
        self.ui
            .rect(hx, 112.0, 316.0, 394.0, Color::new(0.09, 0.04, 0.05, 0.96));
        self.ui
            .rect_lines(hx, 112.0, 316.0, 394.0, 2.0, alpha(card.hero_color, 0.75));
        let blood = Color::new(0.85, 0.18, 0.22, 1.0);
        self.ui.rect(hx, 112.0, 316.0, 5.0, blood);
        self.ui.text(
            tr3("DERROTADO", "DEFEATED", "DERROTADO"),
            hx + 16.0,
            126.0,
            16.0,
            alpha(blood, 0.95),
            Align::Left,
            true,
        );
        self.face_tile(card.hero, hx + 14.0, 150.0, 288.0, enter);
        self.ui.rect_lines(
            hx + 14.0,
            150.0,
            288.0,
            288.0,
            2.0,
            alpha(card.hero_color, 0.45),
        );
        let name = card.hero_name.to_uppercase();
        let size = self.fit_size(&name, 28.0, 16.0, 280.0);
        self.ui
            .text_bold(&name, hx + 16.0, 452.0, size, WHITE, BLACK, Align::Left);
        self.ui
            .rect(hx + 16.0, 488.0, 284.0, 2.0, alpha(blood, 0.45));
    }

    fn defeat_word_header(&self, card: &Card, x: f32, accent: Color) {
        let blood = Color::new(0.95, 0.30, 0.32, 1.0);
        let kicker = tr3("ÚLTIMA PALAVRA", "LAST WORD", "ÚLTIMA PALABRA");
        let size = self.fit_size(kicker, 34.0, 24.0, 540.0);
        self.ui.text_bold(
            kicker,
            x,
            86.0,
            size,
            alpha(blood, 0.98),
            BLACK,
            Align::Left,
        );
        let after = fill(
            tr3(
                "Depois de cair para {foe}",
                "After falling to {foe}",
                "Tras caer ante {foe}",
            ),
            &[("foe", &card.foe_name)],
        );
        let label = self.fit_label(&after, 20.0, 620.0);
        self.ui.text(
            &label,
            x,
            128.0,
            20.0,
            alpha(WHITE, 0.82),
            Align::Left,
            false,
        );
        let rung = format!(
            "{} {:02}/{:02}",
            tr3("LUTA", "FIGHT", "COMBATE"),
            card.index + 1,
            card.total
        );
        self.ui.text(
            &rung,
            1200.0,
            94.0,
            18.0,
            alpha(WHITE, 0.7),
            Align::Right,
            true,
        );
        if card.boss {
            let stamp = tr3("DERROTA PARA CHEFE", "BOSS DEFEAT", "DERROTA ANTE JEFE");
            self.ui.text_bold(
                stamp,
                1200.0,
                122.0,
                16.0,
                alpha(accent, 0.95),
                BLACK,
                Align::Right,
            );
        }
    }
}
