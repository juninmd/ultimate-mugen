use crate::gfx::*;
use crate::poly;

const LEAN: f32 = 0.26;

pub(super) fn lean(side: usize) -> f32 {
    if side == 0 {
        LEAN
    } else {
        -LEAN
    }
}

pub(super) fn quad<P: Fn(f32, f32) -> Vec2>(
    p: &P,
    side: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> [Vec2; 4] {
    let shift = lean(side) * h;
    [
        p(x + shift, y),
        p(x + w + shift, y),
        p(x + w, y + h),
        p(x, y + h),
    ]
}

pub(super) fn grown<P: Fn(f32, f32) -> Vec2>(
    p: &P,
    side: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    by: f32,
) -> [Vec2; 4] {
    let shift = lean(side) * by;
    quad(p, side, x - by - shift, y - by, w + by * 2.0, h + by * 2.0)
}

pub(super) struct Plate {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rim: f32,
    pub accent: Color,
}

pub(super) fn plate<P: Fn(f32, f32) -> Vec2>(p: &P, s: f32, side: usize, b: &Plate) {
    let shape = grown(p, side, b.x, b.y, b.w, b.h, b.rim);
    poly::solid(
        &shape.map(|v| v + vec2(0.0, 1.1 * s)),
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    poly::grad_v(
        &shape,
        Color::new(0.10, 0.09, 0.19, 0.96),
        Color::new(0.03, 0.02, 0.08, 0.96),
    );
}

pub(super) fn rim<P: Fn(f32, f32) -> Vec2>(p: &P, s: f32, side: usize, b: &Plate) {
    let shape = grown(p, side, b.x, b.y, b.w, b.h, b.rim);
    let edge = 0.42 * s;
    poly::outline(&shape, edge, Color::new(1.0, 1.0, 1.0, 0.34));
    draw_line(
        shape[0].x,
        shape[0].y,
        shape[1].x,
        shape[1].y,
        edge,
        Color::new(1.0, 1.0, 1.0, 0.5),
    );
    draw_line(
        shape[3].x,
        shape[3].y,
        shape[2].x,
        shape[2].y,
        0.9 * s,
        b.accent,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_lean_towards_the_timer() {
        let p = |x: f32, y: f32| vec2(x, y);
        let left = quad(&p, 0, 10.0, 0.0, 50.0, 8.0);
        let right = quad(&p, 1, 10.0, 0.0, 50.0, 8.0);
        assert!(left[0].x > left[3].x && right[0].x < right[3].x);
        assert_eq!(left[1].x - left[0].x, 50.0);
    }
}
