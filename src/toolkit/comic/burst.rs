use super::{hash, INK};
use crate::gfx::*;
use crate::poly;
use crate::ui::Ui;
use std::f32::consts::TAU;

const POINTS: usize = 24;
const RIM: f32 = 3.5;

fn spikes(ui: &Ui, (x, y): (f32, f32), (rx, ry): (f32, f32), grow: f32) -> [Vec2; POINTS] {
    std::array::from_fn(|i| {
        let angle = i as f32 * TAU / POINTS as f32;
        let long = if i % 2 == 0 {
            0.82 + 0.3 * hash(i as f32)
        } else {
            0.56
        };
        vec2(
            ui.x(x + angle.cos() * (rx * long + grow)),
            ui.y(y + angle.sin() * (ry * long + grow)),
        )
    })
}

pub fn star(ui: &Ui, at: (f32, f32), reach: f32, color: Color) {
    if color.a >= 1.0 {
        poly::solid(&spikes(ui, at, (reach, reach), RIM), INK);
    }
    splash(ui, at, (reach, reach), color);
}

pub fn splash(ui: &Ui, at: (f32, f32), reach: (f32, f32), color: Color) {
    let shape = spikes(ui, at, reach, 0.0);
    poly::solid(&shape, color);
    let middle = vec2(ui.x(at.0), ui.y(at.1));
    let core = shape.map(|p| middle + (p - middle) * 0.62);
    poly::solid(
        &core,
        poly::with_a(poly::lerp_c(color, WHITE, 0.7), color.a),
    );
}
