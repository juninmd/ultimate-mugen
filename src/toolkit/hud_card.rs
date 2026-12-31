use crate::gfx::*;
use crate::poly;

const CUT: f32 = 0.16;

pub struct Card {
    pub at: Vec2,
    pub size: Vec2,
    pub accent: Color,
    pub alpha: f32,
}

pub fn draw(card: &Card, line: f32) {
    let Card {
        at,
        size,
        accent,
        alpha,
    } = *card;
    let cut = (size.y * CUT).clamp(line * 3.0, line * 9.0);
    let shape = [
        at,
        at + vec2(size.x - cut, 0.0),
        at + vec2(size.x, cut),
        at + size,
        at + vec2(cut, size.y),
        at + vec2(0.0, size.y - cut),
    ];
    poly::grad_v(
        &shape,
        Color::new(0.10, 0.08, 0.20, 0.86 * alpha),
        Color::new(0.03, 0.02, 0.09, 0.90 * alpha),
    );
    poly::outline(&shape, line, Color::new(1.0, 1.0, 1.0, 0.16 * alpha));
    let rail = [
        at,
        at + vec2(line * 2.4, 0.0),
        at + vec2(line * 2.4, size.y - cut + line * 2.4),
        at + vec2(0.0, size.y - cut),
    ];
    poly::solid(&rail, poly::with_a(accent, alpha));
}

impl crate::ui::Ui {
    pub fn hud_card(&self, (x, y, w, h): (f32, f32, f32, f32), accent: Color, alpha: f32) {
        let card = Card {
            at: vec2(self.x(x), self.y(y)),
            size: vec2(w, h) * self.s,
            accent,
            alpha,
        };
        draw(&card, 1.5 * self.s);
    }
}
