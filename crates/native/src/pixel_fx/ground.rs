use super::burst::chip;
use super::noise::{cloud, ease_out, hash, jag, scroll, smooth};
use super::{Brush, Flavor};
use std::f32::consts::TAU;

fn envelope(phase: f32) -> (f32, f32) {
    (ease_out((phase * 2.4).min(1.0)), smooth(0.55, 1.0, phase))
}

fn spires(b: &Brush, x: f32, y: f32) -> f32 {
    let (rise, decay) = envelope(b.phase);
    let mut best = 0.0f32;
    for k in 0..7 {
        let spread = k as f32 / 3.0 - 1.0;
        let tall = b.length * rise * (1.0 - 0.62 * spread.abs()) * (0.8 + 0.25 * hash(k, 31));
        let up = -y / tall.max(0.01);
        if !(0.0..1.0).contains(&up) {
            continue;
        }
        let center = b.size * spread * (1.15 + 0.55 * up);
        let half = b.size * 0.5 * (1.0 - up);
        let across = (x - center) / half.max(0.01);
        if across.abs() < 1.0 {
            let facet = if across < -0.35 {
                0.78
            } else if across < 0.1 {
                0.56
            } else if across < 0.55 {
                0.34
            } else {
                0.12
            };
            best = best.max(facet + up * 0.24);
        }
    }
    let crumble = decay * 1.5 * cloud(x / b.size * 4.0, y / b.size * 4.0);
    if best > 0.0 {
        best - crumble
    } else {
        0.0
    }
}

pub(super) fn pillar(b: &Brush, x: f32, y: f32) -> f32 {
    if matches!(b.flavor, Flavor::Crystal | Flavor::Stone) {
        return spires(b, x, y);
    }
    let (rise, decay) = envelope(b.phase);
    let tall = b.length * rise;
    let up = (-y / tall.max(0.01)).max(0.0);
    let grain = cloud(
        x / b.size * 1.5 + 60.0,
        y / b.size * 1.1 + b.phase * 9.0 + 60.0,
    );
    let flare = 0.95 * (y / (b.size * 0.55)).exp().min(1.0);
    let half = b.size * (0.55 + flare + 0.8 * (grain - 0.35)) * (1.0 - up.powi(3)).max(0.0);
    let sway = b.size * 0.25 * (y / b.size * 1.3 + b.phase * 7.0).sin();
    let floor = if y > 0.0 { y / (b.size * 0.35) } else { 0.0 };
    let licks = 0.55
        * (cloud(
            x / b.size * 4.0 + 5.0,
            y / b.size * 0.9 + b.phase * 12.0 + 90.0,
        ) - 0.45);
    let trunk = 1.0 - (x - sway * up).abs() / half.max(0.01);
    (trunk * 1.1 + if trunk > 0.0 { licks } else { 0.0 } - floor - decay * 1.6 * grain).min(1.0)
}

pub(super) fn ring(b: &Brush, x: f32, y: f32) -> f32 {
    let wide = b.size * (0.5 + 1.8 * ease_out(b.phase));
    let distance = (x / wide).hypot(y / (wide * 0.27));
    let band = 0.34 * (1.0 - b.phase * 0.7);
    let grain = cloud(x / b.size * 3.0 + 3.0, y / b.size * 6.0);
    let hoop = 1.0 - (distance - 1.0).abs() / band - b.phase * 0.8 * grain;
    let mut best = hoop;
    for k in 0..9 {
        let side = (k as f32 / 8.0 * 2.0 - 1.0) * wide * 0.95;
        let height = b.size * (0.3 + 0.9 * hash(k, 4)) * (b.phase * 2.4).sin().max(0.0);
        best = best.max(chip(
            b.flavor,
            x - side,
            y + height,
            b.size * 0.16 * (1.0 - b.phase * 0.6),
        ));
    }
    best.min(1.0)
}

pub(super) fn wave(b: &Brush, x: f32, y: f32) -> f32 {
    let up = -y / (b.size * 2.0);
    if !(0.0..1.0).contains(&up) {
        return 0.0;
    }
    let grain = scroll(-x / b.size * 1.4, up * 4.0 + 70.0, b.phase);
    let crest = b.size * (0.9 + 0.75 * up - 1.5 * up * up);
    let depth = crest - x;
    let back = b.size * 2.6 * (1.0 - up).powf(1.4) * (0.6 + 0.8 * grain);
    if depth < 0.0 || depth > back || back < b.size * 0.08 {
        0.0
    } else {
        (1.0 - depth / back.max(0.01) + (grain - 0.5) * 0.6).clamp(0.02, 1.0)
    }
}

pub(super) fn vortex(b: &Brush, x: f32, y: f32) -> f32 {
    let up = -y / b.length;
    if !(-0.02..=1.0).contains(&up) {
        return 0.0;
    }
    let lean = b.size * 0.25 * (up * 5.0 + b.phase * TAU).sin();
    let radius = b.size * (0.35 + 0.95 * up.max(0.0).powf(0.8));
    let across = (x - lean) / radius;
    if across.abs() > 1.15 {
        return 0.0;
    }
    let turn = across.clamp(-1.0, 1.0).asin() / TAU;
    let stripe = (up * 5.0 + turn * 1.4 - b.phase).rem_euclid(1.0);
    let band = 1.0 - (stripe * 2.0 - 1.0).abs();
    let grain = scroll(across * 2.0, up * 9.0, b.phase);
    let edge = smooth(1.15, 0.7, across.abs()) * smooth(1.0, 0.86, up);
    (band * 1.25 - 0.3 + (grain - 0.5) * 0.6) * edge
}

pub(super) fn dust(b: &Brush, x: f32, y: f32) -> f32 {
    let spread = ease_out(b.phase);
    let mut best = 0.0f32;
    for k in 0..9 {
        let side = (k as f32 / 8.0 * 2.0 - 1.0) * b.size * (0.5 + 1.5 * spread);
        let radius = b.size * (0.28 + 0.34 * hash(k, 13)) * (0.6 + 0.7 * spread);
        let height = radius * 0.55 + b.size * 0.5 * hash(k, 17) * b.phase;
        let (dx, dy) = ((x - side) / radius, (y + height) / radius);
        let shade = 1.0 - dx.hypot(dy);
        if shade > 0.0 {
            best = best.max(0.3 + 0.35 * shade - 0.3 * dy);
        }
    }
    let grain = cloud(x / b.size * 3.2 + 8.0, y / b.size * 3.2 + 8.0);
    if best > 0.0 {
        best - smooth(0.35, 1.0, b.phase) * 1.4 * grain
    } else {
        0.0
    }
}

pub(super) fn bolt(b: &Brush, x: f32, y: f32) -> f32 {
    let beat = (b.phase * 5.0).floor() as i32;
    let decay = smooth(0.45, 1.0, b.phase);
    let width = b.size * (0.42 - 0.3 * decay);
    let trunk = 1.15 - (x - jag(y, b.size * 0.75, b.size * 0.85, beat)).abs() / width;
    let mut best = if y < 0.0 { trunk } else { 0.0 };
    for k in 0..3 {
        let from = -b.length * (0.35 + 0.22 * k as f32);
        let run = y - from;
        if (0.0..b.size * 2.2).contains(&run) {
            let side = if (k + beat) % 2 == 0 { 1.0 } else { -1.0 };
            let path = jag(from, b.size * 0.75, b.size * 0.85, beat)
                + side * run * 0.8
                + jag(run, b.size * 0.4, b.size * 0.3, k + 40);
            best = best.max(0.85 - (x - path).abs() / (width * 0.6) - run / (b.size * 4.0));
        }
    }
    let splash = 1.1 - (x / (b.size * 2.1)).hypot(y / (b.size * 0.42)) - decay;
    best.max(splash).min(1.0)
}
