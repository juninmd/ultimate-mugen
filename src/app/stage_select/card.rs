use super::*;

impl App {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stage_card_draw(
        &mut self,
        i: usize,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        focus: bool,
        rested: bool,
        requested: &mut bool,
    ) {
        let card = self.stage_card(i);
        let [a, b, c] = card.theme;
        let dim = if focus { 1.0 } else { 0.62 };
        let tint = Color::new(dim, dim, dim, 1.0);
        if focus {
            self.draw_stage_glow(x, y, w, h);
        }
        self.ui.gradient_v(x, y, w, h * 0.5, rgb(a), rgb(b));
        self.ui
            .gradient_v(x, y + h * 0.5, w, h * 0.5, rgb(b), rgb(c));
        if let Some(image) = self.stage_preview_gated(i, requested, rested || focus) {
            let zoom = if focus {
                1.0 + 0.04 * (0.5 + 0.5 * (self.ui.t * 0.4).sin())
            } else {
                1.0
            };
            self.stage_image(&image, (x, y, w, h), zoom, tint, false);
        } else if !focus {
            self.ui.rect(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.38));
        }
        if i == 0 {
            self.ui.text_bold(
                "?",
                x + w * 0.5,
                y + h * 0.66,
                h * 0.62,
                alpha(WHITE, 0.92 * dim),
                Color::new(0.02, 0.02, 0.08, 0.85),
                Align::Center,
            );
        }
        let plate = 24.0 * if focus { 1.15 } else { 1.0 };
        self.ui.quad(
            [
                vec2(x, y + h - plate),
                vec2(x + w, y + h - plate),
                vec2(x + w - 6.0, y + h),
                vec2(x, y + h),
            ],
            Color::new(0.0, 0.0, 0.0, 0.66),
        );
        let size = if focus { 15.0 } else { 12.5 };
        let label = self.fit_label(&card.name.to_uppercase(), size, w - 18.0);
        let ink = if focus { WHITE } else { alpha(WHITE, 0.72) };
        self.ui.text(
            &label,
            x + 9.0,
            y + h - plate * 0.3,
            size,
            ink,
            Align::Left,
            true,
        );
        if focus {
            self.stage_epic_tile_shine(x, y, w, h);
            self.ui
                .rect_lines(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 3.0, WHITE);
        } else {
            self.ui.rect_lines(x, y, w, h, 1.0, alpha(WHITE, 0.22));
        }
        if i > 0 && self.is_stage_favorite(i - 1) {
            self.draw_favorite_mark(x + w - 22.0, y + 6.0);
        }
    }
}
