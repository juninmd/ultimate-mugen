use super::*;

impl App {
    pub(super) fn results_epic_backdrop(&self, accent: Color) {
        if !crate::lite::backdrop() {
            return;
        }
        let ui = &self.ui;
        let origin = vec2(ui.x(310.0), ui.y(360.0));
        let reach = 960.0 * ui.s;
        set_blend(Blend::Add);
        for i in 0..10 {
            let f = i as f32;
            let base = f / 10.0 * std::f32::consts::TAU + ui.t * 0.05;
            let half = 0.055;
            let pulse = 0.5 + 0.5 * (ui.t * 0.9 + f * 1.5).sin();
            let edge = |a: f32| origin + vec2(a.cos(), a.sin()) * reach;
            crate::poly::fill(&[origin, edge(base - half), edge(base + half)], |p| {
                let d = ((p - origin).length() / reach).min(1.0);
                alpha(accent, 0.16 * pulse * (1.0 - d))
            });
        }
        set_blend(Blend::Alpha);
    }

    pub(super) fn results_epic_banner(&self, title: &str, accent: Color) {
        let ui = &self.ui;
        let (bx, by, bw, bh) = (468.0, 246.0, 620.0, 66.0);
        ui.quad(
            [
                vec2(bx + 14.0, by),
                vec2(bx + bw, by),
                vec2(bx + bw - 18.0, by + bh),
                vec2(bx, by + bh),
            ],
            Color::new(0.07, 0.03, 0.12, 0.88),
        );
        ui.rect(bx + 2.0, by, 6.0, bh, accent);
        self.menu_epic_sweep(bx, by, bw, bh, 0.9);
        let size = banner_title_size(ui.measure(title, 42.0, true));
        ui.text_bold(
            title,
            488.0,
            279.0 + size * 0.36,
            size,
            hex("#ffcc33"),
            BLACK,
            Align::Left,
        );
    }
}

impl App {
    pub(super) fn results_hall(&mut self, winner: usize, w: usize, title: &str, accent: Color) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.02, 0.01, 0.06, 0.6),
        );
        crate::screen_art::ScreenArt::Results.draw(&self.ui, 1.0);
        self.ui.motes(70, 1.6);
        let e = &self.reg.chars[w];
        self.results_epic_backdrop(accent);
        self.results_panel(accent);
        let pal = if winner == 1 && self.sel.0 == self.sel.1 {
            2
        } else {
            1
        };
        if let Some(d) = e.peek(pal) {
            let t = self.preview_t;
            self.draw_char_fit(
                &d,
                if d.anims.contains_key(&181) { 181 } else { 0 },
                t,
                310.0,
                585.0,
                300.0,
                430.0,
                false,
            );
        }
        self.results_epic_banner(title, accent);
        self.draw_win_line(w, accent);
    }
}

const TITLE_ROOM: f32 = 534.0;

fn banner_title_size(width_at_42: f32) -> f32 {
    (42.0 * TITLE_ROOM / width_at_42.max(1.0)).clamp(24.0, 42.0)
}
