use crate::app::App;
use crate::gfx::*;
use crate::ui::*;
use crate::ui_tokens::*;

const RAY_COUNT: usize = 9;
const EMBER_COUNT: usize = 64;
const GHOST_SIZE: f32 = 230.0;
const GHOST_BUDGET: f32 = 1150.0;
const FIGHTER_X: f32 = 860.0;
const FIGHTER_Y: f32 = 330.0;
const LOGO_PERIOD: f32 = 4.2;
const LOGO_SWEEP: f32 = 0.9;

fn hash(i: f32, k: f32) -> f32 {
    ((i * 12.9898 + k * 78.233).sin() * 43_758.547)
        .fract()
        .abs()
}

impl App {
    fn menu_epic_clip_to_stage(&self) {
        let ui = &self.ui;
        set_scissor(Some((
            ui.x(PANEL_W + 3.0) as i32,
            ui.y(0.0) as i32,
            ((VW - PANEL_W) * ui.s) as i32,
            (VH * ui.s) as i32,
        )));
    }

    pub(super) fn menu_epic_rays(&self, accent: Color) {
        if !crate::lite::backdrop() {
            return;
        }
        let ui = &self.ui;
        self.menu_epic_clip_to_stage();
        let origin = vec2(ui.x(FIGHTER_X), ui.y(FIGHTER_Y));
        let reach = 1100.0 * ui.s;
        set_blend(Blend::Add);
        for i in 0..RAY_COUNT {
            let f = i as f32;
            let base = f / RAY_COUNT as f32 * std::f32::consts::TAU + ui.t * 0.05;
            let half = 0.06 + 0.05 * hash(f, 1.0);
            let pulse = 0.5 + 0.5 * (ui.t * (0.6 + hash(f, 2.0)) + f * 2.0).sin();
            let peak = 0.26 * pulse;
            let edge = |a: f32| origin + vec2(a.cos(), a.sin()) * reach;
            crate::poly::fill(&[origin, edge(base - half), edge(base + half)], |p| {
                let d = ((p - origin).length() / reach).min(1.0);
                alpha(accent, peak * (1.0 - d))
            });
        }
        set_blend(Blend::Alpha);
        set_scissor(None);
    }

    pub(super) fn menu_epic_ghost_title(&self, cur: usize, accent: Color) {
        let ui = &self.ui;
        let title = self.menu_text(crate::app::MENU[cur].0).to_uppercase();
        let size = GHOST_SIZE.min(GHOST_BUDGET / title.chars().count().max(1) as f32 * 1.8);
        let drift = (ui.t * 0.4).sin() * 10.0;
        let tint = crate::poly::lerp_c(accent, WHITE, 0.25);
        self.menu_epic_clip_to_stage();
        ui.text(
            &title,
            VW - 10.0 + drift,
            360.0,
            size,
            alpha(tint, 0.11),
            Align::Right,
            true,
        );
        set_scissor(None);
    }

    pub(super) fn menu_epic_embers(&self, accent: Color) {
        if !crate::lite::backdrop() {
            return;
        }
        let ui = &self.ui;
        for i in 0..EMBER_COUNT {
            let f = i as f32;
            let speed = 40.0 + 70.0 * hash(f, 3.0);
            let life = (ui.t * speed / VH + hash(f, 4.0)).fract();
            let y = VH - life * (VH + 40.0) + 20.0;
            let sway = (ui.t * (0.8 + hash(f, 5.0)) + f).sin() * 24.0;
            let x = PANEL_W + hash(f, 6.0) * (VW - PANEL_W) + sway;
            let fade = (life * 6.0).min(1.0) * (1.0 - life).powf(0.7);
            let flicker = 0.6 + 0.4 * (ui.t * 9.0 + f * 3.7).sin();
            let radius = (1.6 + 2.8 * hash(f, 7.0)) * (1.0 - life * 0.5) * ui.s;
            let hot = Color::new(1.0, 0.72 + 0.2 * hash(f, 8.0), 0.3, 1.0);
            let tint = crate::poly::lerp_c(hot, accent, 0.35 * hash(f, 9.0));
            let (sx, sy) = (ui.x(x), ui.y(y));
            draw_circle(sx, sy, radius * 4.0, alpha(tint, 0.13 * fade * flicker));
            draw_circle(sx, sy, radius * 1.3, alpha(tint, 0.95 * fade * flicker));
        }
    }

    pub(super) fn menu_epic_logo_glow(&self, cx: f32, cy: f32, size: f32, accent: Color) {
        let ui = &self.ui;
        let breathe = 0.8 + 0.2 * (ui.t * 1.6).sin();
        glow(
            ui.x(cx),
            ui.y(cy - size * 0.35),
            size * 3.6 * ui.s,
            alpha(accent, 0.22 * breathe),
        );
    }

    pub(super) fn menu_epic_logo_shine(&self, cx: f32, cy: f32, size: f32) {
        let ui = &self.ui;
        let progress = (ui.t % LOGO_PERIOD) / LOGO_SWEEP;
        if progress > 1.0 {
            return;
        }
        let span = size * 3.8;
        let band = size * 0.55;
        let left = cx - span * 0.5 + span * progress - band * 0.5;
        set_scissor(Some((
            ui.x(left) as i32,
            ui.y(cy - size) as i32,
            (band * ui.s) as i32,
            (size * 1.3 * ui.s) as i32,
        )));
        let pulse = 1.0 + (ui.t * 2.0).sin() * 0.05;
        ui.text(
            "MUGEN",
            cx - size * 0.01,
            cy - size * 0.01,
            size * pulse,
            Color::new(1.0, 1.0, 1.0, 0.95),
            Align::Center,
            true,
        );
        set_scissor(None);
    }

    pub(super) fn menu_epic_edge(&self, accent: Color) {
        let ui = &self.ui;
        let travel = VH + 300.0;
        let y = (ui.t * 260.0) % travel - 150.0;
        let (x0, x1) = (ui.x(PANEL_W - 1.0), ui.x(PANEL_W + 5.0));
        let hot = alpha(crate::poly::lerp_c(accent, WHITE, 0.55), 0.95);
        let clear = alpha(accent, 0.0);
        let band = |top: f32, bottom: f32, from: Color, to: Color| {
            let (a, b) = (ui.y(top), ui.y(bottom));
            crate::poly::grad_v(
                &[vec2(x0, a), vec2(x1, a), vec2(x1, b), vec2(x0, b)],
                from,
                to,
            );
        };
        band(y, y + 75.0, clear, hot);
        band(y + 75.0, y + 150.0, hot, clear);
    }

    pub(super) fn menu_epic_sweep(&self, x: f32, y: f32, reach: f32, h: f32, level: f32) {
        if level <= 0.01 {
            return;
        }
        let ui = &self.ui;
        let p = (ui.t * 0.8) % 1.0;
        let (lo, hi) = (x + 14.0, x + reach - 14.0);
        let at = |v: f32| v.clamp(lo, hi);
        let head = lo + (hi - lo + 90.0) * p;
        let band = [
            vec2(at(head - 90.0), y),
            vec2(at(head - 44.0), y),
            vec2(at(head - 62.0), y + h),
            vec2(at(head - 108.0), y + h),
        ];
        ui.quad(
            band,
            Color::new(
                1.0,
                1.0,
                1.0,
                0.34 * level * (std::f32::consts::PI * p).sin(),
            ),
        );
    }
}
