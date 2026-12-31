use crate::gfx::*;
use crate::ui::*;

const X: f32 = 480.0;
const Y: f32 = 316.0;
const W: f32 = 98.33;
const H: f32 = 84.0;
const GAP: f32 = 8.0;
const P1: &str = "#4aa3ff";
const P2: &str = "#ff4d5e";

fn left_share([left, right]: [f32; 2]) -> f32 {
    let total = left.max(0.0) + right.max(0.0);
    if total <= 0.0 {
        0.5
    } else {
        left.max(0.0) / total
    }
}

fn fit_size(ui: &Ui, text: &str, max: f32, min: f32, bold: bool) -> f32 {
    let room = W - 8.0;
    let mut size = max;
    while size > min && ui.measure(text, size, bold) > room {
        size -= 0.5;
    }
    size
}

pub(super) fn draw(
    ui: &Ui,
    slot: usize,
    label: &str,
    value: &str,
    sides: Option<[f32; 2]>,
    shown: f32,
) {
    let x = X + slot as f32 * (W + GAP);
    ui.gradient_v(
        x,
        Y,
        W,
        H,
        Color::new(0.13, 0.1, 0.25, 0.82 * shown),
        Color::new(0.05, 0.03, 0.12, 0.88 * shown),
    );
    ui.rect_lines(x, Y, W, H, 1.0, Color::new(1.0, 1.0, 1.0, 0.14 * shown));
    let label_size = fit_size(ui, label, 14.0, 8.0, false);
    let value_size = fit_size(ui, value, 23.0, 11.0, true);
    ui.text(
        label,
        x + W * 0.5,
        Y + 23.0,
        label_size,
        hex("#b9c6e6"),
        Align::Center,
        false,
    );
    ui.text(
        value,
        x + W * 0.5,
        Y + 52.0,
        value_size,
        WHITE,
        Align::Center,
        true,
    );
    let (bar_x, bar_y, bar_w) = (x + 12.0, Y + 65.0, W - 24.0);
    let Some(sides) = sides else {
        ui.rect(
            bar_x,
            bar_y,
            bar_w,
            6.0,
            Color::new(1.0, 1.0, 1.0, 0.16 * shown),
        );
        return;
    };
    let split = bar_w * (0.5 + (left_share(sides) - 0.5) * shown);
    ui.rect(bar_x, bar_y, (split - 1.0).max(0.0), 6.0, hex(P1));
    ui.rect(
        bar_x + split + 1.0,
        bar_y,
        (bar_w - split - 1.0).max(0.0),
        6.0,
        hex(P2),
    );
}
