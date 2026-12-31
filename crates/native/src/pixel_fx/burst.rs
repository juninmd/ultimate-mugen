use super::noise::{cloud, ease_out, hash, smooth, spike};
use super::{Brush, Flavor};
use std::f32::consts::{PI, TAU};

struct Style {
    spikes: f32,
    reach: f32,
    sharpness: f32,
    rough: f32,
    debris: i32,
    fall: f32,
}

fn style(flavor: Flavor) -> Style {
    let (spikes, reach, sharpness, rough, debris, fall) = match flavor {
        Flavor::Flame => (6.0, 0.22, 0.8, 1.70, 12, -0.7),
        Flavor::Crystal => (7.0, 0.95, 1.0, 0.0, 12, 0.5),
        Flavor::Arc => (8.0, 1.15, 2.6, 0.35, 8, 0.0),
        Flavor::Liquid => (9.0, 0.55, 1.6, 0.90, 16, 1.1),
        Flavor::Stone => (5.0, 0.20, 0.7, 1.30, 16, 1.3),
        Flavor::Gust => (5.0, 0.55, 1.2, 0.25, 7, 0.0),
        Flavor::Radiant => (8.0, 1.00, 2.0, 0.10, 8, 0.0),
        Flavor::Void => (7.0, 0.80, 1.4, 1.00, 9, -0.4),
    };
    Style {
        spikes,
        reach,
        sharpness,
        rough,
        debris,
        fall,
    }
}

pub(super) fn chip(flavor: Flavor, dx: f32, dy: f32, radius: f32) -> f32 {
    let distance = match flavor {
        Flavor::Crystal | Flavor::Radiant | Flavor::Arc => dx.abs() * 1.5 + dy.abs() * 0.75,
        Flavor::Stone => dx.abs().max(dy.abs()),
        _ => dx.hypot(dy),
    };
    1.0 - distance / radius.max(0.01)
}

fn debris(b: &Brush, style: &Style, x: f32, y: f32) -> f32 {
    let travel = ease_out(b.phase);
    let mut best = 0.0f32;
    for k in 0..style.debris {
        let angle = (k as f32 + hash(k, 3)) / style.debris as f32 * TAU;
        let distance = b.size * (0.4 + travel * (1.0 + 0.8 * hash(k, 7)));
        let drop = style.fall * b.size * b.phase * b.phase;
        let radius = b.size * (0.10 + 0.13 * hash(k, 11)) * (1.0 - b.phase * 0.85);
        best = best.max(chip(
            b.flavor,
            x - angle.cos() * distance,
            y - angle.sin() * distance - drop,
            radius,
        ));
    }
    best * 0.95
}

pub(super) fn impact(b: &Brush, x: f32, y: f32) -> f32 {
    let style = style(b.flavor);
    let radius = x.hypot(y);
    if radius > b.size * 2.4 {
        return 0.0;
    }
    let twist = if matches!(b.flavor, Flavor::Gust | Flavor::Void) {
        radius / b.size * 1.3 + b.phase * 2.0
    } else {
        0.0
    };
    let angle = y.atan2(x) + twist;
    let open = 0.45 + 0.75 * ease_out(b.phase);
    let grain = cloud(
        x / b.size * 2.6 + 40.0,
        y / b.size * 2.6 - b.phase * 3.0 + 40.0,
    );
    let long = 0.65
        + 0.7
            * hash(
                (angle.rem_euclid(TAU) / TAU * style.spikes).floor() as i32,
                21,
            );
    let edge = b.size
        * open
        * (0.62
            + style.reach * long * spike(angle, style.spikes, style.sharpness)
            + style.rough * (grain - 0.5));
    let hollow = b.size * open * 0.95 * smooth(0.25, 1.0, b.phase);
    let shell = ((edge - radius) / (b.size * 0.5)).min(1.0);
    let core = if hollow > 0.0 {
        (radius - hollow) / (b.size * 0.3)
    } else {
        1.0
    };
    let fade = (b.phase - 0.45).max(0.0) * 1.7 * grain;
    (shell.min(core).min(1.0) - fade).max(debris(b, &style, x, y))
}

pub(super) fn slash(b: &Brush, x: f32, y: f32) -> f32 {
    let radius = x.hypot(y * 1.12);
    let outer = b.size * 1.3;
    if radius > outer || radius < b.size * 0.4 {
        return 0.0;
    }
    let head = -2.3 + 3.6 * ease_out((b.phase * 1.5).min(1.0));
    let tail = -2.5 + 3.4 * smooth(0.35, 1.0, b.phase);
    let along = (y.atan2(x) - tail) / (head - tail).max(0.05);
    if !(0.0..=1.0).contains(&along) {
        return 0.0;
    }
    let thickness = b.size
        * 0.62
        * (along.powf(0.8) * PI).sin().max(along * along * 0.55)
        * (1.0 - b.phase * 0.45);
    let depth = outer - radius;
    let body = (1.0 - depth / thickness.max(0.01)).min(depth / (b.size * 0.06));
    let grain = cloud(along * 7.0, radius / b.size * 6.0 + 11.0);
    let torn = (1.0 - along) * grain * (0.5 + b.phase);
    if body <= 0.0 {
        0.0
    } else {
        (0.25 + body * 0.85 + along * 0.2 - torn).min(1.0)
    }
}

pub(super) fn charge(b: &Brush, x: f32, y: f32) -> f32 {
    let radius = x.hypot(y);
    let grain = cloud(x / b.size * 3.0 + 9.0, y / b.size * 3.0 + b.phase * 5.0);
    let swell = b.size * (0.25 + 0.6 * b.phase) * (0.75 + 0.5 * grain);
    let mut best = 1.15 - radius / swell;
    for k in 0..12 {
        let angle = (k as f32 + hash(k, 5) * 0.8) / 12.0 * TAU;
        let near = (b.phase * 1.6 + hash(k, 9)).fract();
        let distance = b.size * (2.0 - 1.7 * near);
        let (along, across) = (
            x * angle.cos() + y * angle.sin(),
            y * angle.cos() - x * angle.sin(),
        );
        let stretch = b.size * (0.16 + 0.34 * near);
        best = best.max(1.0 - (along - distance).abs() / stretch - across.abs() / (b.size * 0.075));
    }
    best.min(1.0)
}
