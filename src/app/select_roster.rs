use super::*;

const NAME_SIZE: f32 = 12.0;
const NAME_SHRINK: f32 = 0.8;

impl App {
    pub(super) fn tile_name(&self, name: &str, tile: f32) -> (String, f32) {
        let (size, room) = ((tile * 0.125).min(NAME_SIZE), tile - 4.0);
        let size = self.fit_size(name, size, size * NAME_SHRINK, room);
        (self.fit_label(name, size, room), size)
    }

    pub(super) fn draw_roster_panel(&self, x: f32, y: f32, w: f32, h: f32, picking: usize) {
        let edge = if picking == 0 {
            hex("#57d4ff")
        } else {
            hex("#ff7794")
        };
        let (left, top, width, height) = (x - 12.0, y - 12.0, w + 24.0, h + 24.0);
        self.ui.rect(
            left,
            top,
            width,
            height,
            Color::new(0.04, 0.035, 0.09, 0.93),
        );
        self.ui
            .rect_lines(left, top, width, height, 1.0, alpha(edge, 0.35));
        self.ui.rect(left, top, width, 2.0, edge);
    }

    pub(super) fn draw_roster_tile(&self, x: f32, y: f32, w: f32, h: f32, tint: Color) {
        self.ui.rect(x, y, w, h, hex("#151022"));
        self.ui
            .gradient_v(x, y, w, h, alpha(tint, 0.44), alpha(tint, 0.08));
        self.ui.rect_lines(x, y, w, h, 1.0, alpha(WHITE, 0.12));
    }

    pub(super) fn draw_mugen_mark(&self, right: f32, name_top: f32) {
        let (w, h) = (36.0, 12.0);
        let (x, y) = (right - w - 3.0, name_top - h - 1.0);
        self.ui.rect(x, y, w, h, Color::new(0.02, 0.03, 0.08, 0.82));
        self.ui.rect(x, y, 2.0, h, hex("#22e8ff"));
        self.ui.text(
            "MUGEN",
            x + w / 2.0 + 1.0,
            y + 9.5,
            9.0,
            hex("#8ff4ff"),
            Align::Center,
            true,
        );
    }
}
