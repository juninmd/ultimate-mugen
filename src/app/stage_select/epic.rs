use super::*;

impl App {
    pub(super) fn stage_epic_header(&self) {
        let ui = &self.ui;
        let (x, y, w, h) = (36.0, 24.0, 390.0, 44.0);
        let accent = hex("#ffcc33");
        ui.quad(
            [
                vec2(x, y),
                vec2(x + w, y),
                vec2(x + w - 16.0, y + h),
                vec2(x - 16.0, y + h),
            ],
            Color::new(0.06, 0.04, 0.12, 0.88),
        );
        ui.rect(x - 4.0, y, 5.0, h, accent);
        ui.text_bold(
            crate::i18n::t("select.choose_stage"),
            x + 12.0,
            y + 32.0,
            28.0,
            accent,
            hex("#12051f"),
            Align::Left,
        );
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
        ui.quad(
            band,
            Color::new(1.0, 0.94, 0.72, 0.24 * (std::f32::consts::PI * p).sin()),
        );
    }
}
