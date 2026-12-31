use super::slant;
use crate::gfx::*;
use crate::poly;

pub(super) const HEIGHT: f32 = 7.4;

pub(super) fn draw<P: Fn(f32, f32) -> Vec2>(
    p: &P,
    s: f32,
    (x, y, w): (f32, f32, f32),
    side: usize,
    accent: Color,
) {
    let shape = slant::quad(p, side, x, y, w, HEIGHT);
    poly::grad_h(
        &shape,
        Color::new(0.05, 0.04, 0.12, 0.94),
        poly::with_a(poly::shade(accent, 0.45), 0.94),
    );
    poly::outline(&shape, 0.5 * s, accent);
}
