pub mod balloon;
pub mod burst;
pub mod ink;
pub mod lettering;
pub mod panel;
pub mod tone;

use crate::gfx::Color;

pub const INK: Color = Color::new(0.05, 0.035, 0.07, 1.0);
pub const PAPER: Color = Color::new(0.9, 0.86, 0.77, 1.0);
pub const CREAM: Color = Color::new(0.98, 0.94, 0.8, 1.0);
pub const FELT: Color = Color::new(0.99, 0.985, 0.97, 1.0);

pub fn hash(seed: f32) -> f32 {
    ((seed * 12.9898).sin() * 43_758.547).fract().abs()
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn spring_in(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    t * t * (2.7 * t + 1.7) + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrances_start_away_and_end_exactly_in_place() {
        for curve in [ease_out, spring_in] {
            assert!(curve(0.0).abs() < 1e-4);
            assert_eq!(curve(1.0), 1.0);
            assert_eq!(curve(9.0), 1.0);
        }
        assert!((0..100)
            .map(|i| spring_in(i as f32 / 100.0))
            .any(|v| v > 1.0));
    }

    #[test]
    fn scattered_values_stay_between_zero_and_one() {
        assert!((0..500)
            .map(|i| hash(i as f32))
            .all(|v| (0.0..1.0).contains(&v)));
    }
}
