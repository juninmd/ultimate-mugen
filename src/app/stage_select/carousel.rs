use super::*;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

pub(super) const CARD_W: f32 = 212.0;
pub(super) const CARD_H: f32 = 119.0;
const CARD_GAP: f32 = 20.0;
const CARD_Y: f32 = 548.0;
const CARD_REACH: usize = 4;
const FOCUS_SCALE: f32 = 1.2;
const FOCUS_LIFT: f32 = 16.0;
const RANDOM_THEME: [[u8; 3]; 3] = [[255, 47, 208], [34, 232, 255], [255, 226, 58]];

pub(super) struct Card {
    pub name: String,
    pub theme: [[u8; 3]; 3],
    pub mugen: bool,
}

impl App {
    pub(super) fn stage_card(&self, i: usize) -> Card {
        if i == 0 {
            return Card {
                name: crate::i18n::t("select.random").to_string(),
                theme: RANDOM_THEME,
                mugen: false,
            };
        }
        let s = &self.reg.stages[i - 1];
        Card {
            name: crate::i18n::stage_names::shown(&s.name).to_string(),
            theme: s.thumb,
            mugen: s.mugen,
        }
    }

    pub(super) fn stage_preview_gated(
        &self,
        i: usize,
        requested: &mut bool,
        rested: bool,
    ) -> Option<Arc<ImageData>> {
        let index = i.checked_sub(1)?;
        let started = self.reg.stage_preview_started(index);
        if !started && (*requested || !rested) {
            return None;
        }
        *requested |= !started;
        self.reg.stage_preview(index)
    }

    pub(super) fn stage_image(
        &mut self,
        image: &Arc<ImageData>,
        (x, y, w, h): (f32, f32, f32, f32),
        zoom: f32,
        tint: Color,
        linear: bool,
    ) {
        let (iw, ih) = (image.w as f32, image.h as f32);
        let (sw, sh) = if iw / ih > w / h {
            (ih * w / h, ih)
        } else {
            (iw, iw * h / w)
        };
        let (sw, sh) = (sw / zoom, sh / zoom);
        let texture = self.g.texture(image, true);
        draw_texture_ex(
            &texture,
            self.ui.x(x),
            self.ui.y(y),
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(w * self.ui.s, h * self.ui.s)),
                source: Some(Rect::new((iw - sw) * 0.5, (ih - sh) * 0.5, sw, sh)),
                linear,
                ..Default::default()
            },
        );
    }

    pub(super) fn stage_hero(&mut self, i: usize, requested: &mut bool) {
        let card = self.stage_card(i);
        let [a, b, c] = card.theme;
        self.ui.gradient_v(0.0, 0.0, VW, VH * 0.5, rgb(a), rgb(b));
        self.ui
            .gradient_v(0.0, VH * 0.5, VW, VH * 0.5, rgb(b), rgb(c));
        let index = i.checked_sub(1);
        let hero = index.and_then(|idx| self.reg.stage_hero_image(idx));
        let hero = hero.or_else(|| self.stage_preview_gated(i, requested, true));
        if let Some(image) = hero {
            let zoom = 1.06 + 0.03 * (self.ui.t * 0.25).sin();
            self.stage_image(&image, (0.0, 0.0, VW, VH), zoom, WHITE, false);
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
        ui.gradient_v(0.0, VH * 0.55, VW, VH * 0.45, shade(0.0), shade(0.92));
        ui.gradient_v(0.0, 0.0, VW, 110.0, shade(0.7), shade(0.0));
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

    pub(super) fn stage_counter(&self, view: &[usize], pos: usize) {
        let accent = crate::tweaks::accent(1.0);
        self.ui.text(
            crate::i18n::tr3("CENÁRIO", "STAGE", "ESCENARIO"),
            VW - 44.0,
            126.0,
            15.0,
            alpha(WHITE, 0.8),
            Align::Right,
            false,
        );
        let count = counter_label(view, pos);
        self.ui.text_bold(
            &count,
            VW - 44.0,
            186.0,
            58.0,
            accent,
            Color::new(0.02, 0.02, 0.08, 0.9),
            Align::Right,
        );
    }

    pub(super) fn stage_carousel(
        &mut self,
        view: &[usize],
        pos: usize,
        rested: bool,
        requested: &mut bool,
    ) -> Option<usize> {
        let n = view.len();
        let step = CARD_W + CARD_GAP;
        let center = crate::spring::follow("stage.rail", pos as f32 * step);
        let lo = pos.saturating_sub(CARD_REACH + 1);
        let hi = (pos + CARD_REACH + 2).min(n);
        let mut clicked = None;
        for k in (lo..hi).filter(|&k| k != pos).chain(std::iter::once(pos)) {
            let focus = k == pos;
            let scale = if focus { FOCUS_SCALE } else { 1.0 };
            let (w, h) = (CARD_W * scale, CARD_H * scale);
            let offset = k as f32 * step - center;
            let clear = CARD_W * (FOCUS_SCALE - 1.0) * 0.5 * (offset / step).clamp(-1.0, 1.0);
            let cx = VW * 0.5 + offset + clear;
            let (x, y) = (
                cx - w * 0.5,
                CARD_Y + CARD_H - h - if focus { FOCUS_LIFT } else { 0.0 },
            );
            if x + w < -40.0 || x > VW + 40.0 {
                continue;
            }
            if self.clicked_rect(x, y, w, h) {
                clicked = Some(k);
            }
            self.stage_card_draw(view[k], x, y, w, h, focus, rested, requested);
        }
        clicked
    }
}

pub(super) fn counter_label(view: &[usize], pos: usize) -> String {
    let total = view.iter().filter(|&&i| i != 0).count();
    match view.get(pos) {
        Some(&i) if i != 0 => {
            let at = view[..=pos].iter().filter(|&&i| i != 0).count();
            format!("{at:02} / {total:02}")
        }
        _ => format!("?? / {total:02}"),
    }
}

#[cfg(test)]
mod counter_tests {
    use super::counter_label;

    #[test]
    fn random_card_is_not_counted_as_a_stage() {
        let view = [0, 3, 7, 9];
        assert_eq!(counter_label(&view, 1), "01 / 03");
        assert_eq!(counter_label(&view, 3), "03 / 03");
    }
}
