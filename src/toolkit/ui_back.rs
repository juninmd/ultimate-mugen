use crate::app::{Mode, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::{alpha, Align, Ui};

const MIN_TOUCH_PX: f32 = 44.0;
const MIN_POINTER_PX: f32 = 24.0;
const EDGE_PX: f32 = 10.0;
const HEIGHT: f32 = 40.0;
const RATIO: f32 = 2.9;

#[derive(Clone, Copy)]
pub struct BackChip {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn has_chip(screen: &Screen) -> bool {
    matches!(
        screen,
        Screen::Select { .. }
            | Screen::Stages { .. }
            | Screen::Tower { .. }
            | Screen::Tournament { .. }
            | Screen::SurvivalOver { .. }
            | Screen::Controls
            | Screen::CharTuning { .. }
            | Screen::StoryStudio { .. }
            | Screen::EpilogueStudio { .. }
            | Screen::Mugen { .. }
            | Screen::Market
            | Screen::Online { .. }
            | Screen::Replays { .. }
            | Screen::PlayerCard { .. }
            | Screen::StoryCheckpoint { .. }
            | Screen::Story { .. }
            | Screen::Settings { .. }
    )
}

#[cfg(target_arch = "wasm32")]
fn insets() -> [f32; 4] {
    crate::web_input::safe_insets()
}

#[cfg(not(target_arch = "wasm32"))]
fn insets() -> [f32; 4] {
    [0.0; 4]
}

fn layout_in(s: f32, ox: f32, oy: f32, screen_w: f32, screen_h: f32, safe: [f32; 4]) -> BackChip {
    let [_, _, bottom, left] = safe;
    let roomy = HEIGHT * s;
    let touch = roomy.max(MIN_TOUCH_PX);
    let edge = EDGE_PX * s.min(1.0);
    let beside = ox >= touch * RATIO + EDGE_PX + left || oy >= touch + EDGE_PX + bottom;
    let (h_px, edge) = if beside {
        (touch, EDGE_PX)
    } else {
        (roomy.max(MIN_POINTER_PX), edge)
    };
    let w_px = h_px * RATIO;
    let x_px = left + edge;
    let y_px = screen_h - bottom - edge - h_px;
    BackChip {
        x: (x_px.min(screen_w - w_px) - ox) / s,
        y: (y_px - oy) / s,
        w: w_px / s,
        h: h_px / s,
    }
}

pub fn layout(ui: &Ui) -> BackChip {
    layout_in(
        ui.s,
        ui.ox,
        ui.oy,
        screen_width(),
        screen_height(),
        insets(),
    )
}

impl BackChip {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }

    pub fn draw(&self, ui: &Ui, hot: bool) {
        ui.adapted_plate(
            self.x,
            self.y,
            self.w,
            self.h,
            hot.then(|| crate::tweaks::accent(0.9)),
        );
        let cy = self.y + self.h * 0.5;
        let a = self.h * 0.2;
        let ax = self.x + self.h * 0.5;
        let arrow = ui.pts(vec![
            vec2(ax + a * 0.5, cy - a),
            vec2(ax - a * 0.7, cy),
            vec2(ax + a * 0.5, cy + a),
        ]);
        poly::solid(&arrow, alpha(WHITE, 0.95));
        ui.text(
            tr3("Voltar", "Back", "Volver"),
            self.x + self.h + (self.w - self.h) * 0.45,
            cy + self.h * 0.16,
            self.h * 0.44,
            WHITE,
            Align::Center,
            true,
        );
    }
}

impl crate::app::App {
    pub(crate) fn back_chip_visible(&self) -> bool {
        let first_storyboard = matches!(&self.screen, Screen::Cutscene { kind: 6, .. })
            && self.arcade_first_storyboard_active();
        let arcade_back = self.mode == Mode::Arcade
            && (matches!(
                &self.screen,
                Screen::Cutscene { kind: 0, .. } | Screen::Vs { .. }
            ) || first_storyboard);
        (has_chip(&self.screen) || arcade_back) && !self.c.touch.enabled && self.trans <= 0.0
    }

    pub(crate) fn back_chip_input(&mut self) {
        if !self.back_chip_visible() {
            return;
        }
        let chip = layout(&self.ui);
        let p = self.ui.to_virtual(mouse_position().into());
        if is_mouse_button_pressed(MouseButton::Left) && chip.contains(p) {
            swallow_pointer();
            self.audio.sfx("back");
            self.c.press_nav(nav::BACK);
        }
    }

    pub(crate) fn back_chip_draw(&self) {
        if !self.back_chip_visible() {
            return;
        }
        let chip = layout(&self.ui);
        let p = self.ui.to_virtual(mouse_position().into());
        chip.draw(&self.ui, chip.contains(p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOOTER_STARTS: f32 = 156.0;

    fn chip(w: f32, h: f32) -> (BackChip, f32, f32) {
        let s = (w / 1280.0).min(h / 720.0);
        let (ox, oy) = ((w - 1280.0 * s) / 2.0, (h - 720.0 * s) / 2.0);
        (layout_in(s, ox, oy, w, h, [0.0; 4]), s, oy)
    }

    #[test]
    fn a_small_window_keeps_the_chip_off_the_footer_of_the_screen() {
        for (w, h) in [
            (640.0, 360.0),
            (854.0, 480.0),
            (960.0, 540.0),
            (1024.0, 576.0),
            (1366.0, 768.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
        ] {
            let (c, s, _) = chip(w, h);
            assert!(c.x + c.w <= FOOTER_STARTS, "{w}x{h}: ends at {}", c.x + c.w);
            assert!(c.h * s >= MIN_POINTER_PX - 0.01);
        }
    }

    #[test]
    fn a_free_border_gives_the_chip_a_touch_sized_target_outside_the_picture() {
        for (w, h) in [
            (640.0, 480.0),
            (800.0, 600.0),
            (1024.0, 768.0),
            (1080.0, 1920.0),
        ] {
            let (c, s, oy) = chip(w, h);
            assert!(c.h * s >= MIN_TOUCH_PX - 0.01, "{w}x{h}");
            assert!(c.y * s + oy >= oy + 720.0 * s, "{w}x{h}: over the picture");
        }
    }

    #[test]
    fn the_chip_stays_inside_the_safe_area() {
        for s in [0.3_f32, 0.5, 1.0, 2.0] {
            let c = layout_in(s, 0.0, 0.0, 1280.0 * s, 720.0 * s, [0.0, 0.0, 20.0, 30.0]);
            assert!(c.x * s >= 30.0 && (c.y + c.h) * s <= 720.0 * s - 20.0);
        }
    }
}
