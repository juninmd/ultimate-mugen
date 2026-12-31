use super::noise::{jag, scroll, smooth};
use super::{Brush, Flavor};
use std::f32::consts::TAU;

fn beat(b: &Brush) -> i32 {
    (b.phase * 8.0).round() as i32
}

fn lance(b: &Brush, x: f32, y: f32) -> f32 {
    let half = b.size * 0.62;
    let taper = if x > 0.0 {
        1.0 - x / (b.size * 1.7)
    } else {
        1.0 + x / (b.size * 2.4)
    };
    let solid = 1.0 - y.abs() / (half * taper).max(0.01);
    let facet = if y < 0.0 { 0.22 } else { -0.12 };
    let trail =
        (scroll(-x / b.size * 2.0, y / b.size * 3.0, b.phase) - 0.62) * 2.4 - y.abs() / b.size;
    if taper > 0.0 && solid > 0.0 {
        (0.35 + solid * 0.6 + facet).clamp(0.05, 1.0)
    } else if x < 0.0 {
        trail + x / (b.size * 9.0)
    } else {
        0.0
    }
}

fn sparks(b: &Brush, x: f32, y: f32) -> f32 {
    let mut best = 0.0f32;
    for k in 0..6 {
        let angle = (k as f32 + 0.5 * ((beat(b) + k) % 2) as f32) / 6.0 * TAU;
        let (along, across) = (
            x * angle.cos() + y * angle.sin(),
            y * angle.cos() - x * angle.sin(),
        );
        if along < 0.0 || along > b.size * 1.7 {
            continue;
        }
        let path = jag(along, b.size * 0.32, b.size * 0.3, k * 7 + beat(b) * 13);
        best = best.max(1.0 - (across - path).abs() / (b.size * 0.13));
    }
    best * 0.8
}

pub(super) fn orb(b: &Brush, x: f32, y: f32) -> f32 {
    if b.flavor == Flavor::Crystal {
        return lance(b, x, y);
    }
    let grain = scroll(-x / b.size * 1.5, y / b.size * 2.4 + 20.0, b.phase);
    let radius = x.hypot(y);
    let ball = (1.12 + 0.35 * (grain - 0.5) - radius / b.size) * 1.25;
    let reach = if matches!(b.flavor, Flavor::Arc | Flavor::Stone) {
        2.2
    } else {
        4.0
    };
    let along = (-x / (b.size * reach)).clamp(0.0, 1.0);
    let width = b.size * (1.0 - along).powf(0.7) * (0.55 + 0.75 * grain);
    let wag = b.size * 0.22 * ((along * 6.0 - b.phase * TAU).sin()) * along;
    let tail = if x < 0.0 {
        0.9 - along * 0.75 - (y - wag).abs() / width.max(0.01) * 0.9
    } else {
        0.0
    };
    let extra = if matches!(b.flavor, Flavor::Arc | Flavor::Radiant) {
        sparks(b, x, y)
    } else {
        0.0
    };
    ball.max(tail).max(extra).min(1.0)
}

pub(super) fn beam(b: &Brush, x: f32, y: f32) -> f32 {
    let grain = scroll(-x / b.size * 0.9, y / b.size * 1.6 + 30.0, b.phase);
    let mouth = 0.75 * (-(x / b.size).powi(2)).exp();
    let tip = smooth(b.length + b.size * 1.6, b.length - b.size * 0.4, x);
    let start = smooth(-b.size * 1.5, 0.0, x);
    let half = b.size * (0.72 + 0.55 * (grain - 0.4) + mouth) * tip * start;
    let trunk = (1.0 - y.abs() / half.max(0.01)) * 1.35;
    let swing = (x / (b.size * 1.5) - b.phase * TAU).sin();
    let strand = if x > 0.0 && x < b.length {
        0.9 - (y - swing * b.size * 1.25).abs() / (b.size * 0.2)
    } else {
        0.0
    };
    let arcs = if b.flavor == Flavor::Arc {
        1.0 - (y - jag(x, b.size * 0.8, b.size * 1.5, beat(b))).abs() / (b.size * 0.16)
    } else {
        0.0
    };
    trunk.max(strand).max(arcs * tip * start).min(1.0)
}

pub(super) fn crescent(b: &Brush, x: f32, y: f32) -> f32 {
    let lift = y / b.size;
    if lift.abs() > 1.2 {
        return 0.0;
    }
    let bow = (1.0 - (lift / 1.2).powi(2)).max(0.0);
    let front = b.size * (bow.sqrt() * 1.15 - 0.35);
    let depth = front - x;
    let thickness = b.size * 0.46 * bow.powf(1.3);
    let blade = if depth >= 0.0 && depth < thickness {
        1.0 - depth / thickness * 0.75
    } else {
        0.0
    };
    let grain = scroll(-x / b.size * 1.3, lift * 5.0 + 50.0, b.phase);
    let wake = if depth >= 0.0 {
        (grain - 0.38) * 1.7 * bow - depth / (b.size * 2.6)
    } else {
        0.0
    };
    blade.max(wake)
}
