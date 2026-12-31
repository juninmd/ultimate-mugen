use crate::app::App;
use crate::gfx::*;
use crate::ui::*;
use crate::ui_tokens::*;

const FIGHTER_X: f32 = 860.0;
const FIGHTER_Y: f32 = 370.0;
const VIGNETTE: f32 = 150.0;
const CURTAIN_SECONDS: f32 = 1.1;
const CURTAIN_HEIGHT: f32 = 90.0;

impl App {
    pub(super) fn menu_epic_front(&self, accent: Color) {
        self.menu_epic_kick(accent);
        self.menu_epic_caption(accent);
        self.menu_epic_curtain();
    }

    pub(super) fn menu_epic_vignette(&self) {
        let ui = &self.ui;
        let dark = Color::new(0.02, 0.01, 0.06, 0.6);
        let clear = Color::new(0.02, 0.01, 0.06, 0.0);
        let (x0, x1) = (ui.x(PANEL_W + 3.0), ui.x(VW));
        let (y0, y1) = (ui.y(0.0), ui.y(VH));
        let top = ui.y(VIGNETTE);
        crate::poly::grad_v(
            &[vec2(x0, y0), vec2(x1, y0), vec2(x1, top), vec2(x0, top)],
            dark,
            clear,
        );
        let edge = ui.x(VW - VIGNETTE);
        crate::poly::grad_h(
            &[vec2(edge, y0), vec2(x1, y0), vec2(x1, y1), vec2(edge, y1)],
            clear,
            dark,
        );
    }

    fn menu_epic_kick(&self, accent: Color) {
        let kick = self.menu_focus.kick();
        if kick <= 0.0 {
            return;
        }
        let ui = &self.ui;
        let progress = 1.0 - kick;
        set_scissor(Some((
            ui.x(PANEL_W + 3.0) as i32,
            ui.y(0.0) as i32,
            ((VW - PANEL_W) * ui.s) as i32,
            (VH * ui.s) as i32,
        )));
        let radius = (40.0 + 520.0 * progress * (2.0 - progress)) * ui.s;
        draw_circle_lines(
            ui.x(FIGHTER_X),
            ui.y(FIGHTER_Y),
            radius,
            (6.0 * kick + 1.0) * ui.s,
            alpha(accent, 0.55 * kick),
        );
        let lead = PANEL_W - 200.0 + (VW - PANEL_W + 400.0) * progress;
        let slash = [
            vec2(lead, 0.0),
            vec2(lead + 90.0, 0.0),
            vec2(lead - 70.0, VH),
            vec2(lead - 160.0, VH),
        ];
        ui.quad(
            slash,
            alpha(crate::poly::lerp_c(accent, WHITE, 0.5), 0.55 * kick),
        );
        ui.rect(
            PANEL_W + 3.0,
            0.0,
            VW - PANEL_W - 3.0,
            VH,
            Color::new(1.0, 1.0, 1.0, 0.16 * kick * kick),
        );
        set_scissor(None);
    }

    fn menu_epic_caption(&self, accent: Color) {
        let (_, now, _) = self.menu_art.transition();
        let Some(index) = self.menu_fighter_index(now) else {
            return;
        };
        let fade = self.menu_art_fade().clamp(0.0, 1.0);
        let ui = &self.ui;
        let (x, baseline) = (PANEL_W + 40.0, 58.0);
        let name = self.fit_label(&self.reg.chars[index].name.to_uppercase(), 30.0, 260.0);
        ui.rect(x, baseline - 30.0, 5.0, 38.0, alpha(accent, fade));
        ui.text_bold(
            &name,
            x + 18.0,
            baseline,
            30.0,
            Color::new(1.0, 1.0, 1.0, fade),
            Color::new(0.05, 0.02, 0.1, fade),
            Align::Left,
        );
    }

    fn menu_epic_curtain(&self) {
        let t = (self.screen_t / CURTAIN_SECONDS).clamp(0.0, 1.0);
        if t >= 1.0 {
            return;
        }
        let bar = CURTAIN_HEIGHT * (1.0 - t).powi(3) * self.ui.s;
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, bar, BLACK);
        draw_rectangle(0.0, h - bar, w, bar, BLACK);
    }
}
