use super::*;

const BAND_TOP: f32 = 560.0;
const BAND_BOTTOM: f32 = 250.0;
const STRIPE_GAP: f32 = 26.0;
const GHOST_SIZE: f32 = 230.0;

fn band_x(y: f32) -> f32 {
    BAND_TOP + (BAND_BOTTOM - BAND_TOP) * (y / VH)
}

impl App {
    pub(super) fn select_backdrop(&self, i: usize) {
        let ui = &self.ui;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), hex("#0a0a0e"));
        crate::screen_art::ScreenArt::Select.draw(ui, 0.28);
        let Some(fighter) = self.reg.chars.get(i) else {
            return;
        };
        let tint = rgb(fighter.color);
        let deep = crate::poly::lerp_c(tint, BLACK, 0.55);
        let swap = crate::spring::follow("select.band", i as f32);
        let wipe = ((swap - i as f32).abs() * 220.0).min(260.0);
        let edge = |y: f32| band_x(y) - wipe;
        let band = [
            vec2(0.0, 0.0),
            vec2(edge(0.0), 0.0),
            vec2(edge(VH), VH),
            vec2(0.0, VH),
        ];
        crate::poly::grad_h(
            &band.map(|p| vec2(ui.x(p.x), ui.y(p.y))),
            alpha(deep, 0.92),
            alpha(tint, 0.88),
        );
        let shift = BAND_TOP - BAND_BOTTOM;
        let mut x = STRIPE_GAP;
        while x + 3.0 < edge(0.0) {
            ui.quad(
                [
                    vec2(x, 0.0),
                    vec2(x + 3.0, 0.0),
                    vec2(x + 3.0 - shift, VH),
                    vec2(x - shift, VH),
                ],
                Color::new(0.0, 0.0, 0.0, 0.14),
            );
            x += STRIPE_GAP;
        }
        ui.quad(
            [
                vec2(edge(0.0), 0.0),
                vec2(edge(0.0) + 5.0, 0.0),
                vec2(edge(VH) + 5.0, VH),
                vec2(edge(VH), VH),
            ],
            alpha(WHITE, 0.85),
        );
        let ghost = self
            .names_up
            .get(i)
            .map(|n| n.split_whitespace().next().unwrap_or("").to_string())
            .unwrap_or_default();
        let drift = (ui.t * 0.35).sin() * 12.0;
        ui.text(
            &ghost,
            -18.0 + drift,
            420.0,
            GHOST_SIZE,
            Color::new(1.0, 1.0, 1.0, 0.09),
            Align::Left,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_slants_from_wide_top_to_narrow_bottom() {
        assert_eq!(band_x(0.0), BAND_TOP);
        assert_eq!(band_x(VH), BAND_BOTTOM);
        assert!(band_x(VH * 0.5) < BAND_TOP && band_x(VH * 0.5) > BAND_BOTTOM);
    }
}
