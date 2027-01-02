use super::throne_speech::{self, Legacy};
use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;

impl App {
    pub(super) fn draw_throne_speech_choice(
        &mut self,
        hero: usize,
        hero_name: &str,
        hero_col: Color,
        boss_name: &str,
        pick: Legacy,
        t: f32,
    ) {
        let accent = hex("#f2c14e");
        self.throne_backdrop(hero_col, accent);
        let hero_id = self
            .reg
            .chars
            .get(hero)
            .map(|c| c.id.clone())
            .unwrap_or_default();
        let kicker = format!(
            "{} / {}",
            tr3("ARCADE CONCLUIDO", "ARCADE CLEAR", "ARCADE COMPLETADO"),
            throne_speech::title()
        );
        let ks = self.fit_size(&kicker, 30.0, 18.0, 700.0);
        self.ui
            .text_bold(&kicker, 420.0, 56.0, ks, accent, BLACK, Align::Left);
        self.draw_throne_hero(hero, hero_name, hero_col);
        let x = 420.0;
        let name_size = self.fit_size(hero_name, 52.0, 30.0, 760.0);
        self.ui
            .text_bold(hero_name, x, 128.0, name_size, WHITE, BLACK, Align::Left);
        let after = throne_speech::conquered_line(hero_name, boss_name);
        self.ui
            .text(&after, x, 178.0, 24.0, alpha(WHITE, 0.86), Align::Left, false);
        let quote = throne_speech::opening(&hero_id);
        self.draw_throne_quote(x, 230.0, 760.0, quote, hero_col);
        let prompt = throne_speech::prompt();
        self.ui
            .text(prompt, x, 392.0, 24.0, accent, Align::Left, true);
        self.draw_throne_option(x, 430.0, 360.0, Legacy::Oathkeeper, pick);
        self.draw_throne_option(x + 390.0, 430.0, 360.0, Legacy::Wanderer, pick);
        let hint = tr3(
            "ESQ/DIR escolher   OK/ENTER confirmar",
            "LEFT/RIGHT choose   OK/ENTER confirm",
            "IZQ/DER elegir   OK/ENTER confirmar",
        );
        let a = if t > 0.35 { 0.9 } else { 0.2 };
        self.ui
            .text(hint, VW / 2.0, 690.0, 20.0, Color::new(1.0, 1.0, 1.0, a), Align::Center, false);
    }

    pub(super) fn draw_throne_speech_legacy(
        &mut self,
        hero: usize,
        hero_name: &str,
        hero_col: Color,
        legacy: Legacy,
        t: f32,
    ) {
        let accent = match legacy {
            Legacy::Oathkeeper => hex("#7fd6ff"),
            Legacy::Wanderer => hex("#f2c14e"),
            Legacy::None => WHITE,
        };
        self.throne_backdrop(hero_col, accent);
        let hero_id = self
            .reg
            .chars
            .get(hero)
            .map(|c| c.id.clone())
            .unwrap_or_default();
        let kicker = tr3("LEGADO DO TRONO", "THRONE LEGACY", "LEGADO DEL TRONO");
        self.ui
            .text_bold(kicker, 420.0, 56.0, 30.0, alpha(accent, 0.95), BLACK, Align::Left);
        self.draw_throne_hero(hero, hero_name, hero_col);
        let badge = legacy.label();
        let bs = self.fit_size(badge, 56.0, 30.0, 760.0);
        self.ui
            .text_bold(badge, 420.0, 150.0, bs, accent, BLACK, Align::Left);
        let sub = legacy.vow();
        self.ui
            .text(sub, 420.0, 210.0, 24.0, alpha(WHITE, 0.88), Align::Left, false);
        let line = throne_speech::closing(&hero_id, legacy);
        self.draw_throne_quote(420.0, 270.0, 760.0, line, accent);
        let seal = throne_speech::seal_line(hero_name, legacy);
        let ss = self.fit_size(&seal, 26.0, 16.0, 760.0);
        self.ui.rect(420.0, 470.0, 760.0, 2.0, alpha(accent, 0.45));
        self.ui
            .text_bold(&seal, 420.0, 500.0, ss, accent, BLACK, Align::Left);
        let hint = tr3(
            "OK / ENTER continuar",
            "OK / ENTER to continue",
            "OK / ENTER para continuar",
        );
        let a = if t > 0.35 { 0.9 } else { 0.2 };
        self.ui
            .text(hint, VW / 2.0, 690.0, 20.0, Color::new(1.0, 1.0, 1.0, a), Align::Center, false);
    }

    fn throne_backdrop(&self, hero_col: Color, accent: Color) {
        self.ui.gradient_v(
            0.0,
            0.0,
            VW,
            VH,
            Color::new(0.04, 0.03, 0.08, 1.0),
            Color::new(0.01, 0.01, 0.02, 1.0),
        );
        self.ui.quad(
            [
                vec2(0.0, 0.0),
                vec2(520.0, 0.0),
                vec2(380.0, VH),
                vec2(0.0, VH),
            ],
            alpha(hero_col, 0.12),
        );
        self.ui.rect(0.0, 0.0, VW, 8.0, accent);
        self.ui.rect(0.0, VH - 8.0, VW, 8.0, alpha(accent, 0.65));
        if !crate::tweaks::current().reduce_motion {
            self.ui.motes(48, 1.0);
        }
    }

    fn draw_throne_hero(&mut self, hero: usize, hero_name: &str, hero_col: Color) {
        let hx = 64.0;
        self.ui.rect(hx + 5.0, 117.0, 316.0, 394.0, Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui
            .rect(hx, 112.0, 316.0, 394.0, Color::new(0.06, 0.05, 0.11, 0.96));
        self.ui
            .rect_lines(hx, 112.0, 316.0, 394.0, 2.0, alpha(hero_col, 0.9));
        self.ui.rect(hx, 112.0, 316.0, 5.0, hero_col);
        let label = tr3("HEROI", "HERO", "HEROE");
        self.ui
            .text(label, hx + 16.0, 126.0, 16.0, alpha(hero_col, 0.95), Align::Left, true);
        self.face_tile(hero, hx + 14.0, 150.0, 288.0, 1.0);
        self.ui
            .rect_lines(hx + 14.0, 150.0, 288.0, 288.0, 2.0, alpha(hero_col, 0.55));
        let name = hero_name.to_uppercase();
        let size = self.fit_size(&name, 28.0, 16.0, 280.0);
        self.ui
            .text_bold(&name, hx + 16.0, 452.0, size, WHITE, BLACK, Align::Left);
    }

    fn draw_throne_quote(&self, x: f32, y: f32, w: f32, text: &str, accent: Color) {
        let _ = w;
        self.ui.rect(x, y, 6.0, 120.0, alpha(accent, 0.9));
        self.ui.rect(x + 6.0, y, 754.0, 120.0, Color::new(0.0, 0.0, 0.0, 0.28));
        let mut line = String::new();
        let mut row = 0.0f32;
        for word in text.split_whitespace() {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if next.chars().count() > 54 && !line.is_empty() {
                self.ui.text(&line, x + 24.0, y + 20.0 + row * 30.0, 24.0, alpha(WHITE, 0.96), Align::Left, false);
                row += 1.0;
                line = word.to_string();
                if row >= 3.0 { break; }
            } else {
                line = next;
            }
        }
        if !line.is_empty() && row < 4.0 {
            self.ui.text(&line, x + 24.0, y + 20.0 + row * 30.0, 24.0, alpha(WHITE, 0.96), Align::Left, false);
        }
    }

    fn draw_throne_option(&self, x: f32, y: f32, w: f32, opt: Legacy, pick: Legacy) {
        let on = opt == pick;
        let col = match opt {
            Legacy::Oathkeeper => hex("#7fd6ff"),
            Legacy::Wanderer => hex("#f2c14e"),
            Legacy::None => WHITE,
        };
        let bg = if on { Color::new(0.12, 0.10, 0.18, 0.96) } else { Color::new(0.05, 0.04, 0.08, 0.88) };
        let border = if on { alpha(col, 0.95) } else { alpha(WHITE, 0.18) };
        self.ui.rect(x, y, w, 170.0, bg);
        self.ui.rect_lines(x, y, w, 170.0, if on { 3.0 } else { 1.5 }, border);
        self.ui.rect(x, y, w, 5.0, if on { col } else { alpha(col, 0.25) });
        let mark = if on { ">" } else { " " };
        let name = format!("{mark} {}", opt.card_name());
        let ns = self.fit_size(&name, 28.0, 18.0, w - 32.0);
        self.ui
            .text_bold(&name, x + 16.0, y + 28.0, ns, if on { col } else { alpha(WHITE, 0.8) }, BLACK, Align::Left);
        let vow = opt.vow();
        let mut line = String::new();
        let mut row = 0.0f32;
        for word in vow.split_whitespace() {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if next.chars().count() > 28 && !line.is_empty() {
                self.ui.text(&line, x + 16.0, y + 78.0 + row * 24.0, 20.0, alpha(WHITE, if on { 0.95 } else { 0.62 }), Align::Left, false);
                row += 1.0; line = word.to_string(); if row >= 2.0 { break; }
            } else { line = next; }
        }
        if !line.is_empty() && row < 3.0 {
            self.ui.text(&line, x + 16.0, y + 78.0 + row * 24.0, 20.0, alpha(WHITE, if on { 0.95 } else { 0.62 }), Align::Left, false);
        }
        if on {
            let tag = tr3("ESCOLHIDO", "CHOSEN", "ELEGIDO");
            self.ui.text(tag, x + w - 16.0, y + 140.0, 16.0, col, Align::Right, true);
        }
    }
}
