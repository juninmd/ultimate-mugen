use super::{Banner, Vfx};
use crate::comic::{panel::Panel, INK};
use crate::gfx::*;
use crate::ui::{Align, Ui, VW};

const ROW: f32 = 58.0;
const BOX_ABOVE_BASELINE: f32 = 28.0;
const VISIBLE: usize = 2;
const PLATE_H: f32 = 50.0;
const SLANT: f32 = 18.0;
const EDGE_H: f32 = 3.0;

fn presence(t: f32) -> f32 {
    ((1.6 - t) / 0.4).clamp(0.0, 1.0)
}

impl Vfx {
    pub fn below_banners(&self, min_top: f32) -> f32 {
        let rows: f32 = self.newest_banners().map(|b| presence(b.t)).sum();
        if rows <= 0.0 {
            return min_top;
        }
        min_top.max(self.banner_top - BOX_ABOVE_BASELINE + ROW * rows)
    }

    fn newest_banners(&self) -> impl Iterator<Item = &Banner> {
        self.banners
            .iter()
            .skip(self.banners.len().saturating_sub(VISIBLE))
    }

    pub fn draw_banners(&self, ui: &Ui) {
        let mut top = self.banner_top - BOX_ABOVE_BASELINE;
        for b in self.newest_banners() {
            if self.comic.on {
                draw_strip(ui, b, top)
            } else {
                draw_plate(ui, b, top)
            }
            top += ROW * presence(b.t);
        }
    }
}

fn slanted(cx: f32, y: f32, half: f32, h: f32) -> [Vec2; 4] {
    [
        vec2(cx - half + SLANT, y),
        vec2(cx + half, y),
        vec2(cx + half - SLANT, y + h),
        vec2(cx - half, y + h),
    ]
}

fn draw_strip(ui: &Ui, b: &Banner, top: f32) {
    let shown = presence(b.t).min((b.t / 0.08).min(1.0));
    let ink = |a: f32| Color {
        a: a * shown,
        ..INK
    };
    let color = Color::new(b.col[0], b.col[1], b.col[2], shown);
    let widest = ui
        .measure(&b.text, 25.0, true)
        .max(ui.measure(&b.sub, 13.0, false));
    let half = (widest / 2.0 + 30.0).max(120.0);
    let top = top - 10.0 * (1.0 - crate::comic::ease_out(b.t / 0.16));
    let h = if b.sub.is_empty() {
        PLATE_H - 14.0
    } else {
        PLATE_H
    };
    let cx = VW / 2.0;
    Panel::strip(ui, (cx, top), (half, h), color);
    ui.text(&b.text, cx, top + 26.0, 25.0, ink(1.0), Align::Center, true);
    if !b.sub.is_empty() {
        ui.text(
            &b.sub,
            cx,
            top + 43.0,
            13.0,
            ink(0.85),
            Align::Center,
            false,
        );
    }
}

fn draw_plate(ui: &Ui, b: &Banner, top: f32) {
    let shown = presence(b.t).min((b.t / 0.08).min(1.0));
    let opened = 1.0 - (1.0 - (b.t / 0.2).min(1.0)).powi(3);
    let accent = |k: f32, a: f32| Color::new(b.col[0] * k, b.col[1] * k, b.col[2] * k, a * shown);
    let cx = VW / 2.0;
    let widest = ui
        .measure(&b.text, 27.0, true)
        .max(ui.measure(&b.sub, 13.0, false));
    let half = (widest / 2.0 + 46.0).max(150.0) * (0.35 + 0.65 * opened);
    let h = if b.sub.is_empty() {
        PLATE_H - 12.0
    } else {
        PLATE_H
    };
    ui.quad(
        slanted(cx, top, half, h),
        Color::new(0.03, 0.03, 0.08, 0.8 * shown),
    );
    ui.quad(slanted(cx, top, half, h), accent(0.55, 0.22));
    let edge = SLANT * EDGE_H / h;
    let (left, right, bottom) = (cx - half, cx + half - SLANT, top + h);
    ui.quad(
        [
            vec2(left + edge, bottom - EDGE_H),
            vec2(right + edge, bottom - EDGE_H),
            vec2(right, bottom),
            vec2(left, bottom),
        ],
        accent(1.0, 0.95),
    );
    ui.quad(
        slanted(cx - half - 1.0 + 15.0, top, 15.0, h),
        accent(1.0, 0.95),
    );
    let sweep = cx - half + 2.0 * half * ((b.t - 0.1) / 0.45).clamp(0.0, 1.0);
    if (0.1..0.55).contains(&b.t) && sweep + 24.0 < cx + half {
        ui.quad(
            slanted(sweep, top, 22.0, h),
            Color::new(1.0, 1.0, 1.0, 0.18 * shown),
        );
    }
    let grow = 1.0 + 0.22 * (1.0 - (b.t / 0.12).min(1.0));
    ui.text_bold(
        &b.text,
        cx + 4.0,
        top + 27.0,
        27.0 * grow,
        Color::new(1.0, 1.0, 1.0, shown),
        accent(0.28, 1.0),
        Align::Center,
    );
    if !b.sub.is_empty() {
        ui.text(
            &b.sub,
            cx + 4.0,
            top + 43.0,
            13.0,
            Color::new(
                0.55 + b.col[0] * 0.45,
                0.55 + b.col[1] * 0.45,
                0.55 + b.col[2] * 0.45,
                shown,
            ),
            Align::Center,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ribbons_clear_every_banner_and_slide_back_as_they_fade() {
        let mut v = Vfx::new();
        assert_eq!(v.below_banners(116.0), 116.0);
        v.banner("A", "", [1.0; 3]);
        v.banner("B", "", [1.0; 3]);
        let stacked = v.below_banners(116.0);
        assert!(stacked >= v.banner_top + ROW + 11.5);
        v.banners[1].t = 1.5;
        assert!(v.below_banners(116.0) < stacked);
    }
}
