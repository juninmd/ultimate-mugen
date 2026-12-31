use super::{ease_out, spring_in, tone, CREAM, FELT, INK};
use crate::gfx::*;
use crate::poly;
use crate::ui::{Ui, VH, VW};

pub const ENTRANCE: f32 = 0.38;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    pub corners: [(f32, f32); 4],
}

pub struct Lens {
    ox: f32,
    oy: f32,
    s: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Focus {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}

impl Focus {
    pub const WHOLE: Focus = Focus {
        x: VW / 2.0,
        y: VH / 2.0,
        zoom: 1.0,
    };

    pub const fn on(x: f32, y: f32, zoom: f32) -> Focus {
        Focus { x, y, zoom }
    }
}

impl Panel {
    pub const fn new(corners: [(f32, f32); 4]) -> Panel {
        Panel { corners }
    }

    pub fn bounds(&self) -> Rect {
        let wide = self
            .corners
            .iter()
            .fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let tall = self
            .corners
            .iter()
            .fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        Rect::new(wide.0, tall.0, wide.1 - wide.0, tall.1 - tall.0)
    }

    pub fn middle(&self) -> (f32, f32) {
        let sum = self
            .corners
            .iter()
            .fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
        (sum.0 / 4.0, sum.1 / 4.0)
    }

    pub fn moved(&self, dx: f32, dy: f32, scale: f32) -> Panel {
        let (cx, cy) = self.middle();
        Panel {
            corners: self
                .corners
                .map(|(x, y)| (cx + (x - cx) * scale + dx, cy + (y - cy) * scale + dy)),
        }
    }

    pub fn arriving(&self, t: f32, from: (f32, f32)) -> Panel {
        let k = spring_in(t / ENTRANCE);
        self.moved(
            from.0 * (1.0 - k),
            from.1 * (1.0 - k),
            1.12 - 0.12 * ease_out(t / ENTRANCE),
        )
    }

    pub fn screen(&self, ui: &Ui) -> [Vec2; 4] {
        self.corners.map(|(x, y)| vec2(ui.x(x), ui.y(y)))
    }

    pub fn fill(&self, ui: &Ui, top: Color, bottom: Color) {
        poly::grad_v(&self.screen(ui), top, bottom);
    }

    pub fn border(&self, ui: &Ui, width: f32, color: Color) {
        let [a, b, c, d] = self.corners;
        for (from, to) in [(a, b), (b, c), (c, d), (d, a)] {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let reach = width * 0.5 / (dx * dx + dy * dy).sqrt().max(1.0);
            let (ex, ey) = (dx * reach, dy * reach);
            draw_line(
                ui.x(from.0 - ex),
                ui.y(from.1 - ey),
                ui.x(to.0 + ex),
                ui.y(to.1 + ey),
                width * ui.s,
                color,
            );
        }
    }

    pub fn drop_shadow(&self, ui: &Ui) {
        poly::solid(
            &self.moved(7.0, 9.0, 1.0).screen(ui),
            Color::new(INK.r, INK.g, INK.b, 0.35),
        );
    }

    pub fn strip(ui: &Ui, (cx, top): (f32, f32), (half, h): (f32, f32), color: Color) {
        let see = |c: Color, a: f32| Color {
            a: a * color.a,
            ..c
        };
        let sheet = Panel::new([
            (cx - half + 7.0, top),
            (cx + half, top - 3.0),
            (cx + half - 7.0, top + h),
            (cx - half, top + h + 3.0),
        ]);
        poly::solid(&sheet.moved(5.0, 6.0, 1.0).screen(ui), see(INK, 0.4));
        sheet.fill(
            ui,
            see(FELT, 0.94),
            see(poly::lerp_c(CREAM, color, 0.35), 0.94),
        );
        sheet.border(ui, 3.0, see(INK, 1.0));
    }

    pub fn note(ui: &Ui, area: Rect, accent: Color) {
        let Rect { x, y, w, h } = area;
        let sheet = Panel::new([
            (x + 10.0, y),
            (x + w, y - 5.0),
            (x + w - 10.0, y + h),
            (x, y + h + 5.0),
        ]);
        sheet.drop_shadow(ui);
        sheet.fill(ui, FELT, CREAM);
        set_clip(Some(&sheet.screen(ui)));
        let dots = Color {
            a: 0.3,
            ..poly::lerp_c(CREAM, accent, 0.6)
        };
        tone::halftone(
            ui,
            Rect::new(x, y + h * 0.4, w, h * 0.6 + 6.0),
            tone::Dense::Bottom,
            dots,
        );
        set_clip(None);
        sheet.border(ui, 4.0, INK);
    }

    fn lens(&self, focus: Focus) -> (f32, f32, f32) {
        let area = self.bounds();
        let k = (area.w / VW).max(area.h / VH) * focus.zoom.max(1.0);
        let (half_w, half_h) = (area.w / 2.0 / k, area.h / 2.0 / k);
        let x = focus.x.clamp(half_w, (VW - half_w).max(half_w));
        let y = focus.y.clamp(half_h, (VH - half_h).max(half_h));
        (
            area.x + area.w / 2.0 - x * k,
            area.y + area.h / 2.0 - y * k,
            k,
        )
    }

    pub fn open(&self, ui: &mut Ui, focus: Focus) -> Lens {
        let outer = Lens {
            ox: ui.ox,
            oy: ui.oy,
            s: ui.s,
        };
        let (x, y, k) = self.lens(focus);
        set_clip(Some(&self.screen(ui)));
        (ui.ox, ui.oy, ui.s) = (ui.x(x), ui.y(y), ui.s * k);
        outer
    }

    pub fn close(outer: Lens, ui: &mut Ui) {
        (ui.ox, ui.oy, ui.s) = (outer.ox, outer.oy, outer.s);
        set_clip(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLANTED: Panel =
        Panel::new([(100.0, 50.0), (500.0, 40.0), (450.0, 300.0), (80.0, 310.0)]);

    #[test]
    fn a_scene_seen_through_a_panel_always_covers_it() {
        for focus in [
            Focus::WHOLE,
            Focus::on(0.0, 0.0, 1.4),
            Focus::on(1280.0, 720.0, 3.0),
            Focus::on(300.0, 500.0, 0.2),
        ] {
            let (x, y, k) = SLANTED.lens(focus);
            let area = SLANTED.bounds();
            assert!(x <= area.x + 0.01 && y <= area.y + 0.01, "{focus:?}");
            assert!(
                x + VW * k >= area.x + area.w - 0.01 && y + VH * k >= area.y + area.h - 0.01,
                "{focus:?}"
            );
        }
    }

    #[test]
    fn a_panel_lands_exactly_on_its_place() {
        let landed = SLANTED.arriving(9.0, (900.0, 0.0));
        for (a, b) in landed.corners.iter().zip(SLANTED.corners) {
            assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
        }
        assert!(SLANTED.arriving(0.0, (900.0, 0.0)).bounds().x > 800.0);
    }
}
