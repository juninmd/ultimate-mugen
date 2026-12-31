use super::*;
use crate::ui_tokens::*;

fn square_crop(w: f32, h: f32) -> Rect {
    let side = w.min(h);
    Rect::new((w - side) * 0.5, 0.0, side, side)
}

impl App {
    pub(crate) fn face_tile(&mut self, index: usize, x: f32, y: f32, size: f32, opacity: f32) {
        let Some(entry) = self.reg.chars.get(index) else {
            return;
        };
        if entry.mugen && !entry.has_portrait_attempt() {
            entry.stream_portrait();
        }
        let face = if entry.mugen {
            entry.portrait()
        } else {
            entry.tile_portrait(1)
        };
        let back = rgb(entry.color);
        let initial = entry
            .name
            .chars()
            .next()
            .map(String::from)
            .unwrap_or_default()
            .to_uppercase();
        let ui = &self.ui;
        ui.gradient_v(
            x,
            y,
            size,
            size,
            Color::new(back.r * 0.75, back.g * 0.75, back.b * 0.75, opacity),
            Color::new(back.r * 0.25, back.g * 0.25, back.b * 0.3, opacity),
        );
        let Some((image, w, h)) =
            face.and_then(|p| p.image.clone().map(|im| (im, p.width, p.height)))
        else {
            ui.text(
                &initial,
                x + size * 0.5,
                y + size * 0.7,
                size * 0.6,
                Color::new(1.0, 1.0, 1.0, 0.5 * opacity),
                Align::Center,
                true,
            );
            return;
        };
        if self.draw_bust(&image, Rect::new(x, y, size, size), opacity) {
            return;
        }
        let crop = square_crop(w, h);
        let (texture, scale) = self.portrait_texture(&image, size / crop.w);
        let source = Rect::new(
            crop.x * scale,
            crop.y * scale,
            crop.w * scale,
            crop.h * scale,
        );
        draw_texture_ex(
            &texture,
            self.ui.x(x),
            self.ui.y(y),
            Color::new(1.0, 1.0, 1.0, opacity),
            DrawTextureParams {
                dest_size: Some(vec2(size * self.ui.s, size * self.ui.s)),
                source: Some(source),
                ..Default::default()
            },
        );
    }

    pub(crate) fn slanted_button(
        &self,
        (x, y, w, h): (f32, f32, f32, f32),
        label: &str,
        color: Color,
        glow: f32,
    ) {
        const SLANT: f32 = 16.0;
        let ui = &self.ui;
        let shape = |grow: f32| {
            [
                vec2(x + SLANT - grow, y - grow),
                vec2(x + w + grow, y - grow),
                vec2(x + w - SLANT + grow, y + h + grow),
                vec2(x - grow, y + h + grow),
            ]
        };
        ui.quad(shape(5.0), alpha(color, 0.25 * glow));
        let corners = shape(0.0).map(|q| vec2(ui.x(q.x), ui.y(q.y)));
        crate::poly::grad_v(
            &corners,
            color,
            Color::new(color.r * 0.72, color.g * 0.62, color.b * 0.6, 1.0),
        );
        crate::poly::outline(&corners, ui.s.max(1.0), alpha(WHITE, 0.45 + 0.4 * glow));
        let size = self.fit_size(label, TEXT_LG, 14.0, w - 48.0);
        ui.text(
            label,
            x + w * 0.5,
            y + h * 0.5 + size * 0.36,
            size,
            hex("#12051f"),
            Align::Center,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tall_portrait_keeps_the_head_and_a_wide_one_its_center() {
        let tall = square_crop(120.0, 140.0);
        assert_eq!((tall.x, tall.y, tall.w, tall.h), (0.0, 0.0, 120.0, 120.0));
        let wide = square_crop(200.0, 100.0);
        assert_eq!((wide.x, wide.w), (50.0, 100.0));
    }
}
