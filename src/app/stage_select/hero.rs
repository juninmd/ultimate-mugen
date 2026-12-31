use super::*;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

impl App {
    pub(super) fn stage_image(
        &mut self,
        image: &Arc<ImageData>,
        (x, y, w, h): (f32, f32, f32, f32),
        zoom: f32,
        tint: Color,
        linear: bool,
    ) -> (Texture2D, Rect) {
        let (iw, ih) = (image.w as f32, image.h as f32);
        let (sw, sh) = if iw / ih > w / h {
            (ih * w / h, ih)
        } else {
            (iw, iw * h / w)
        };
        let (sw, sh) = (sw / zoom, sh / zoom);
        let source = Rect::new((iw - sw) * 0.5, (ih - sh) * 0.5, sw, sh);
        let texture = self.g.texture(image, true);
        draw_texture_ex(
            &texture,
            self.ui.x(x),
            self.ui.y(y),
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(w * self.ui.s, h * self.ui.s)),
                source: Some(source),
                linear,
                ..Default::default()
            },
        );
        (texture, source)
    }

    pub(super) fn stage_hero(&mut self, i: usize, requested: &mut bool) {
        let card = self.stage_card(i);
        let [a, b, c] = card.theme;
        let (left, right) = crate::wide_art::span(&self.ui);
        let wide = right - left;
        self.ui
            .gradient_v(left, 0.0, wide, VH * 0.5, rgb(a), rgb(b));
        self.ui
            .gradient_v(left, VH * 0.5, wide, VH * 0.5, rgb(b), rgb(c));
        let index = i.checked_sub(1);
        let hero = index.and_then(|idx| self.reg.stage_hero_image(idx));
        let hero = hero.or_else(|| self.stage_preview_gated(i, requested, true));
        if let Some(image) = hero {
            let zoom = 1.06 + 0.03 * (self.ui.t * 0.25).sin();
            let (texture, source) =
                self.stage_image(&image, (0.0, 0.0, VW, VH), zoom, WHITE, false);
            crate::wide_art::extend(&self.ui, &texture, source, WHITE);
        }
        let shade = |a: f32| Color::new(0.0, 0.0, 0.02, a);
        let ui = &self.ui;
        crate::poly::grad_h(
            &[
                vec2(0.0, 0.0),
                vec2(ui.x(VW * 0.62), 0.0),
                vec2(ui.x(VW * 0.62), screen_height()),
                vec2(0.0, screen_height()),
            ],
            shade(0.82),
            shade(0.0),
        );
        ui.gradient_v(left, VH * 0.55, wide, VH * 0.45, shade(0.0), shade(0.92));
        ui.gradient_v(left, 0.0, wide, 110.0, shade(0.7), shade(0.0));
        let title = card.name.to_uppercase();
        let size =
            (78.0 * VW * 0.6 / self.ui.measure(&title, 78.0, true).max(1.0)).clamp(40.0, 78.0);
        let title = self.fit_label(&title, size, VW * 0.62);
        let pop = crate::spring::follow("stage.title", i as f32);
        let slide = ((pop - i as f32).abs() * 60.0).min(80.0);
        let accent = crate::tweaks::accent(1.0);
        self.ui.text(
            &title,
            54.0 + 6.0 - slide,
            236.0 + 6.0,
            size,
            accent,
            Align::Left,
            true,
        );
        self.ui.text_bold(
            &title,
            54.0 - slide,
            236.0,
            size,
            WHITE,
            Color::new(0.02, 0.02, 0.08, 0.9),
            Align::Left,
        );
        if card.mugen {
            self.ui.rect(58.0, 256.0, 74.0, 22.0, hex("#22e8ff"));
            self.ui
                .text("MUGEN", 95.0, 273.0, 15.0, BLACK, Align::Center, true);
        }
        if let Some(id) = index.and_then(|idx| self.reg.stage_native_id(idx)) {
            let tagline = crate::stages::meta::tagline(id);
            if !tagline.is_empty() {
                let accent = crate::tweaks::accent(1.0);
                self.ui.rect(54.0 - slide, 318.0, 4.0, 20.0, accent);
                self.ui.text(
                    tagline,
                    68.0 - slide,
                    334.0,
                    19.0,
                    alpha(WHITE, 0.86),
                    Align::Left,
                    false,
                );
                let element = crate::stages::meta::element(id);
                if !element.is_empty() {
                    self.ui.text(
                        &element.to_uppercase(),
                        68.0 - slide,
                        362.0,
                        13.0,
                        alpha(accent, 0.88),
                        Align::Left,
                        true,
                    );
                }
            }
        }
    }
}
