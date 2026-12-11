use super::*;

impl App {
    pub(super) fn stage_epic_backdrop(&self) {
        if !crate::lite::backdrop() {
            return;
        }
        let ui = &self.ui;
        let origin = vec2(ui.x(VW * 0.5), ui.y(VH * 0.42));
        let reach = 900.0 * ui.s;
        let accent = hex("#ffcc33");
        set_blend(Blend::Add);
        for i in 0..8 {
            let f = i as f32;
            let base = f / 8.0 * std::f32::consts::TAU + ui.t * 0.03;
            let half = 0.055;
            let pulse = 0.5 + 0.5 * (ui.t * 0.8 + f * 1.9).sin();
            let edge = |a: f32| origin + vec2(a.cos(), a.sin()) * reach;
            crate::poly::fill(&[origin, edge(base - half), edge(base + half)], |p| {
                let d = ((p - origin).length() / reach).min(1.0);
                alpha(accent, 0.09 * pulse * (1.0 - d))
            });
        }
        set_blend(Blend::Alpha);
    }

    pub(super) fn stage_epic_header(&self) {
        let ui = &self.ui;
        let (x, y, w, h) = (36.0, 24.0, 390.0, 44.0);
        let accent = hex("#ffcc33");
        ui.quad(
            [vec2(x, y), vec2(x + w, y), vec2(x + w - 16.0, y + h), vec2(x - 16.0, y + h)],
            Color::new(0.06, 0.04, 0.12, 0.88),
        );
        ui.rect(x - 4.0, y, 5.0, h, accent);
        ui.text_bold(crate::i18n::t("select.choose_stage"), x + 12.0, y + 32.0, 28.0, accent, hex("#12051f"), Align::Left);
    }

    pub(super) fn stage_epic_tile_shine(&self, x: f32, y: f32, w: f32, h: f32) {
        let ui = &self.ui;
        let p = (ui.t * 0.75) % 1.0;
        let head = x + (w + 80.0) * p;
        let clamp = |v: f32| v.clamp(x, x + w);
        let band = [
            vec2(clamp(head - 64.0), y),
            vec2(clamp(head - 24.0), y),
            vec2(clamp(head - 44.0), y + h),
            vec2(clamp(head - 84.0), y + h),
        ];
        ui.quad(band, Color::new(1.0, 0.94, 0.72, 0.24 * (std::f32::consts::PI * p).sin()));
    }
}
