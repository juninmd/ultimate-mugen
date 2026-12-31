use super::*;

const RAY_COUNT: usize = 10;
const EMBER_COUNT: usize = 48;

fn hash(i: f32, k: f32) -> f32 {
    ((i * 12.9898 + k * 78.233).sin() * 43_758.547)
        .fract()
        .abs()
}

impl App {
    pub(super) fn title_epic_backdrop_fx(&self) {
        if !crate::lite::backdrop() {
            return;
        }
        let ui = &self.ui;
        let gold = hex("#ffcc55");
        let origin = vec2(ui.x(VW * 0.5), ui.y(72.0));
        let reach = 980.0 * ui.s;
        set_blend(Blend::Add);
        for i in 0..RAY_COUNT {
            let f = i as f32;
            let base = f / RAY_COUNT as f32 * std::f32::consts::TAU + ui.t * 0.04;
            let half = 0.05 + 0.04 * hash(f, 1.0);
            let pulse = 0.5 + 0.5 * (ui.t * (0.7 + hash(f, 2.0)) + f * 1.7).sin();
            let edge = |a: f32| origin + vec2(a.cos(), a.sin()) * reach;
            crate::poly::fill(&[origin, edge(base - half), edge(base + half)], |p| {
                let d = ((p - origin).length() / reach).min(1.0);
                alpha(gold, 0.16 * pulse * (1.0 - d))
            });
        }
        set_blend(Blend::Alpha);
        for i in 0..EMBER_COUNT {
            let f = i as f32;
            let speed = 32.0 + 58.0 * hash(f, 3.0);
            let life = (ui.t * speed / VH + hash(f, 4.0)).fract();
            let y = VH - life * (VH + 30.0) + 15.0;
            let sway = (ui.t * (0.7 + hash(f, 5.0)) + f).sin() * 22.0;
            let x = hash(f, 6.0) * VW + sway;
            let fade = (life * 5.0).min(1.0) * (1.0 - life).powf(0.75);
            let r = (1.5 + 2.4 * hash(f, 7.0)) * (1.0 - life * 0.4) * ui.s;
            let tint = crate::poly::lerp_c(hex("#ff7a33"), gold, hash(f, 8.0));
            let (sx, sy) = (ui.x(x), ui.y(y));
            draw_circle(sx, sy, r * 3.5, alpha(tint, 0.14 * fade));
            draw_circle(sx, sy, r * 1.2, alpha(tint, 0.9 * fade));
        }
    }

    pub(super) fn title_epic_logo(&self) {
        let ui = &self.ui;
        let cx = VW * 0.5;
        let pulse = 0.85 + 0.15 * (ui.t * 1.8).sin();
        crate::glow::glow(
            ui.x(cx),
            ui.y(52.0),
            220.0 * ui.s,
            alpha(hex("#ffb844"), 0.24 * pulse),
        );
        let reveal = ((self.screen_t - 0.25) / 1.1).clamp(0.0, 1.0);
        let reveal = 1.0 - (1.0 - reveal).powi(3);
        let (span, edge) = (560.0, cx - 280.0 + 560.0 * reveal);
        if reveal < 1.0 {
            set_scissor(Some((
                ui.x(cx - span * 0.5) as i32,
                ui.y(0.0) as i32,
                ((span * reveal) * ui.s) as i32,
                (96.0 * ui.s) as i32,
            )));
        }
        ui.text_bold(
            "ULTIMATE MUGEN",
            cx,
            64.0,
            52.0,
            hex("#fff2c4"),
            hex("#140e29"),
            Align::Center,
        );
        if reveal < 1.0 {
            set_scissor(None);
            let flare = (1.0 - reveal) * reveal * 4.0;
            ui.quad(
                [
                    vec2(edge - 3.0, 6.0),
                    vec2(edge + 3.0, 6.0),
                    vec2(edge + 3.0, 90.0),
                    vec2(edge - 3.0, 90.0),
                ],
                Color::new(1.0, 1.0, 1.0, flare),
            );
            crate::glow::glow(
                ui.x(edge),
                ui.y(48.0),
                120.0 * ui.s,
                alpha(hex("#ffe9b0"), 0.6 * flare),
            );
            return;
        }
        let period = (ui.t % 3.8) / 0.85;
        if period <= 1.0 {
            let span = 520.0;
            let band = 46.0;
            let left = cx - span * 0.5 + span * period - band * 0.5;
            set_scissor(Some((
                ui.x(left) as i32,
                ui.y(14.0) as i32,
                (band * ui.s) as i32,
                (64.0 * ui.s) as i32,
            )));
            ui.text_bold(
                "ULTIMATE MUGEN",
                cx,
                64.0,
                52.0,
                Color::new(1.0, 1.0, 1.0, 0.95),
                hex("#140e29"),
                Align::Center,
            );
            set_scissor(None);
        }
    }

    pub(super) fn title_epic_start(&self, hovered: bool) {
        let ui = &self.ui;
        let (bx, by, bw, bh) = (VW * 0.5 - 126.0, 612.0, 252.0, 52.0);
        let pulse = 0.82 + 0.18 * (ui.t * 4.0).sin();
        let accent = if hovered {
            hex("#ffe077")
        } else {
            hex("#ffaa33")
        };
        ui.quad(
            [
                vec2(bx + 14.0, by - 4.0),
                vec2(bx + bw + 4.0, by - 4.0),
                vec2(bx + bw - 14.0, by + bh + 4.0),
                vec2(bx - 4.0, by + bh + 4.0),
            ],
            alpha(accent, 0.22 * pulse),
        );
        ui.quad(
            [
                vec2(bx + 12.0, by),
                vec2(bx + bw, by),
                vec2(bx + bw - 12.0, by + bh),
                vec2(bx, by + bh),
            ],
            Color::new(0.06, 0.03, 0.11, 0.94),
        );
        let gloss = [
            vec2(bx + 12.0, by + 2.0),
            vec2(bx + bw - 2.0, by + 2.0),
            vec2(bx + bw - 8.0, by + bh * 0.45),
            vec2(bx + 6.0, by + bh * 0.45),
        ]
        .map(|q| vec2(ui.x(q.x), ui.y(q.y)));
        crate::poly::grad_v(&gloss, alpha(accent, 0.30 * pulse), alpha(accent, 0.0));
        self.menu_epic_sweep(bx, by, bw, bh, pulse);
        ui.text_bold(
            crate::i18n::tr3("INICIAR", "START", "INICIAR"),
            VW * 0.5,
            646.0,
            25.0,
            WHITE,
            hex("#12051f"),
            Align::Center,
        );
    }
}
