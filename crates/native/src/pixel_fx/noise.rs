use std::f32::consts::TAU;

pub(super) fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}

pub(super) fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

fn lattice(x: f32, y: f32, period: i32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let at = |dx: i32, dy: i32| {
        let column = ix as i32 + dx;
        hash(
            if period > 0 {
                column.rem_euclid(period)
            } else {
                column
            },
            iy as i32 + dy,
        )
    };
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * sx;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * sx;
    upper + (lower - upper) * sy
}

pub(super) fn cloud(x: f32, y: f32) -> f32 {
    lattice(x, y, 0) * 0.65 + lattice(x * 2.0 + 17.0, y * 2.0 + 5.0, 0) * 0.35
}

pub(super) const LOOP: i32 = 8;

pub(super) fn scroll(x: f32, y: f32, phase: f32) -> f32 {
    let shifted = x + phase * LOOP as f32;
    lattice(shifted, y, LOOP) * 0.65 + lattice(shifted * 2.0, y * 2.0 + 9.0, LOOP * 2) * 0.35
}

pub(super) fn spike(angle: f32, count: f32, sharpness: f32) -> f32 {
    let t = (angle / TAU * count).rem_euclid(1.0);
    (1.0 - (t * 2.0 - 1.0).abs()).powf(sharpness)
}

pub(super) fn jag(along: f32, step: f32, reach: f32, seed: i32) -> f32 {
    let t = along / step;
    let cell = t.floor();
    let at = |offset: i32| (hash(cell as i32 + offset, seed) * 2.0 - 1.0) * reach;
    at(0) + (at(1) - at(0)) * (t - cell)
}
