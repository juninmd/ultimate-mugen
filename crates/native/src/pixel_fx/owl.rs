use super::noise::scroll;
use super::Brush;
use std::f32::consts::{PI, TAU};

const EYE: f32 = 0.3;

fn body(s: f32, x: f32, y: f32) -> f32 {
    1.0 - (x / (s * 0.85)).hypot(y / (s * 0.34)) * 0.55
}

fn head(s: f32, x: f32, y: f32) -> f32 {
    let round = 1.0 - (x - s * 0.72).hypot(y) / (s * 0.4);
    let ear = 1.0 - (x - s * 0.62).abs() / (s * 0.16) - (y.abs() - s * 0.4).abs() / (s * 0.2);
    if round > 0.0 {
        0.75 + round * 0.25
    } else {
        ear
    }
}

fn wing(s: f32, span: f32, x: f32, y: f32) -> f32 {
    let out = y.abs() / span;
    if out >= 1.0 {
        return 0.0;
    }
    let lead = s * (0.42 + 0.3 * (out * PI * 0.8).sin() - 0.95 * out.powi(3));
    let quills = 0.76 + 0.24 * (out * PI * 5.0).sin().abs();
    let chord = s * 1.15 * (1.0 - out).powf(0.45) * quills;
    let depth = lead - x;
    if depth < 0.0 || depth > chord {
        return 0.0;
    }
    1.0 - depth / chord * 0.72
}

pub(super) fn owl(b: &Brush, x: f32, y: f32) -> f32 {
    let s = b.size;
    let flap = (b.phase * TAU).sin();
    let shape = body(s, x, y)
        .max(head(s, x, y))
        .max(wing(s, s * (1.35 + 0.28 * flap), x, y));
    let eye = (x - s * 0.86).hypot(y.abs() - s * 0.16) < s * 0.1;
    let wake = if x < 0.0 {
        (scroll(-x / s * 1.4, y / s * 3.2 + 70.0, b.phase) - 0.45) * 1.9 - y.abs() / (s * 1.6)
            + x / (s * 5.0)
    } else {
        0.0
    };
    if eye {
        EYE
    } else {
        shape.max(wake).min(1.0)
    }
}
