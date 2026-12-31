use super::slant;
use crate::gfx::*;
use crate::poly;

const WIDTH: f32 = 6.0;
const HEIGHT: f32 = 2.6;
const PITCH: f32 = 7.6;

pub(super) fn width(rounds: i32) -> f32 {
    rounds.max(0) as f32 * PITCH
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2>(
    p: &P,
    s: f32,
    side: usize,
    inner: f32,
    y: f32,
    won: i32,
    rounds: i32,
) {
    for index in 0..rounds {
        let offset = index as f32 * PITCH;
        let x = if side == 0 {
            inner - WIDTH - offset
        } else {
            inner + offset
        };
        poly::solid(
            &slant::grown(p, side, x, y, WIDTH, HEIGHT, 0.7),
            Color::new(0.03, 0.02, 0.08, 0.9),
        );
        let pip = slant::quad(p, side, x, y, WIDTH, HEIGHT);
        if index < won {
            poly::solid(
                &slant::grown(p, side, x, y, WIDTH, HEIGHT, 1.3),
                Color::new(1.0, 0.7, 0.15, 0.25),
            );
            poly::grad_v(
                &pip,
                Color::new(1.0, 0.95, 0.6, 1.0),
                Color::new(1.0, 0.6, 0.1, 1.0),
            );
        } else {
            poly::solid(&pip, Color::new(1.0, 1.0, 1.0, 0.10));
            poly::outline(&pip, 0.35 * s, Color::new(1.0, 1.0, 1.0, 0.45));
        }
    }
}
