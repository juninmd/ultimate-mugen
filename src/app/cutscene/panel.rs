use super::direction::ease;
use super::stagecraft::{light, LETTERBOX};
use super::Page;
use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::*;

const BOX: (f32, f32, f32, f32) = (90.0, 574.0, 1100.0, 104.0);
const TEXT_SIZE: f32 = 22.0;
const LETTERS_PER_SECOND: f32 = 48.0;

pub(super) fn spoken(page: &Page, t: f32) -> (usize, bool) {
    let total = page.text.chars().count();
    let shown = ((t * LETTERS_PER_SECOND) as usize).min(total);
    (shown, shown >= total)
}

impl App {
    pub(super) fn scene_bars(&self, (act, scene): (&str, &str), accent: Color, page: usize, pages: usize) {
        self.ui.rect(0.0, 0.0, VW, 56.0, BLACK);
        self.ui.rect(0.0, VH - LETTERBOX, VW, LETTERBOX, BLACK);
        self.ui.text(act, 94.0, 24.0, 14.0, light(accent), Align::Left, true);
        self.ui.text(scene, 94.0, 44.0, 18.0, WHITE, Align::Left, true);
        self.ui.text(&format!("{}/{}", page + 1, pages), 1186.0, 38.0, 15.0, hex("#a49cc0"), Align::Right, true);
    }

    pub(super) fn scene_card(&self, (title, sub): (&str, &str), accent: Color, t: f32) {
        let k = ease((t - 0.8) / 0.7);
        if k <= 0.0 {
            return;
        }
        let size = self.fit_size(title, 54.0, 26.0, 1000.0);
        let x = 94.0 - (1.0 - k) * 60.0;
        let wide = self.ui.measure(title, size, true).max(320.0);
        let band = [(0.0, 104.0), (wide + 260.0, 104.0), (wide + 200.0, 224.0), (0.0, 224.0)].map(|(a, b)| vec2(self.ui.x(a), self.ui.y(b)));
        poly::grad_h(&band, Color::new(0.0, 0.0, 0.0, 0.72 * k), Color::new(0.0, 0.0, 0.0, 0.0));
        self.ui.rect(x, 178.0, wide * k, 3.0, alpha(accent, k));
        self.ui.text_bold(title, x, 166.0, size, alpha(WHITE, k), Color::new(0.0, 0.0, 0.0, k), Align::Left);
        self.ui.text(sub, x, 206.0, 20.0, alpha(light(accent), k), Align::Left, true);
    }

    pub(super) fn scene_panel(&self, name: &str, col: Color, page: &Page, t: f32, hint: &str) {
        let (x, y, w, h) = BOX;
        let s = self.ui.s;
        let shape = |x: f32, y: f32, w: f32, h: f32| -> Vec<Vec2> {
            [(x + 14.0, y), (x + w, y), (x + w - 14.0, y + h), (x, y + h)].iter().map(|&(a, b)| vec2(self.ui.x(a), self.ui.y(b))).collect()
        };
        let body = shape(x, y, w, h);
        poly::grad_v(&body, Color::new(0.05, 0.03, 0.12, 0.9), Color::new(0.02, 0.01, 0.06, 0.94));
        poly::outline(&body, 2.0 * s, alpha(col, 0.9));
        poly::grad_h(&shape(x, y - 30.0, 400.0, 30.0), alpha(col, 0.95), alpha(col, 0.35));
        self.ui.text(name, x + 22.0, y - 8.0, self.fit_size(name, 20.0, 12.0, 360.0), WHITE, Align::Left, true);
        let (shown, done) = spoken(page, t);
        let text: String = page.text.chars().take(shown).collect();
        let (mut line, mut row) = (String::new(), y + 33.0);
        for word in text.split(' ') {
            if self.ui.measure(&format!("{line} {word}"), TEXT_SIZE, false) > 1040.0 {
                self.ui.text(&line, x + 26.0, row, TEXT_SIZE, WHITE, Align::Left, false);
                row += 28.0;
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        self.ui.text(&line, x + 26.0, row, TEXT_SIZE, WHITE, Align::Left, false);
        if done {
            let c = vec2(self.ui.x(1160.0), self.ui.y(y + h - 18.0));
            let blink = Color::new(1.0, 1.0, 1.0, 0.5 + 0.5 * (self.ui.t * 5.0).sin().abs());
            poly::solid(&[c + vec2(-7.0, -8.0) * s, c + vec2(8.0, 0.0) * s, c + vec2(-7.0, 8.0) * s], blink);
        }
        self.ui.text(hint, 1240.0, 702.0, 14.0, Color::new(1.0, 1.0, 1.0, 0.45), Align::Right, false);
    }
}

pub(super) fn hint(kind: u8, last: bool) -> &'static str {
    if kind == 0 {
        return tr3(
            "ENTER/A avançar · START pular · ESC/B voltar",
            "ENTER/A next · START skip · ESC/B back",
            "ENTER/A avanzar · START saltar · ESC/B volver",
        );
    }
    if last {
        tr3("ENTER/A voltar ao menu · ESC/START pular", "ENTER/A back to menu · ESC/START skip", "ENTER/A volver al menú · ESC/START saltar")
    } else {
        tr3("ENTER/A avançar · ESC/START pular", "ENTER/A next · ESC/START skip", "ENTER/A avanzar · ESC/START saltar")
    }
}
