use super::*;

const HALO_LAYERS: usize = 4;

impl App {
    pub(super) fn draw_stage_glow(&self, x: f32, y: f32, w: f32, h: f32) {
        let pulse = 0.5 + 0.5 * (self.ui.t * 6.0).sin();
        let accent = crate::tweaks::accent(1.0);
        for k in (1..=HALO_LAYERS).rev() {
            let pad = 3.0 + k as f32 * (4.0 + 3.0 * pulse);
            let fall = 1.0 - k as f32 / (HALO_LAYERS as f32 + 1.0);
            self.ui.rect(
                x - pad,
                y - pad,
                w + pad * 2.0,
                h + pad * 2.0,
                alpha(accent, 0.09 * fall * (0.6 + 0.4 * pulse)),
            );
        }
        self.ui.rect_lines(
            x - 7.0,
            y - 7.0,
            w + 14.0,
            h + 14.0,
            2.0,
            alpha(accent, 0.5 + 0.4 * pulse),
        );
        self.draw_cursor_corners(
            x - 3.0,
            y - 3.0,
            w + 6.0,
            h + 6.0,
            3.0 + pulse,
            26.0,
            accent,
        );
    }
}
