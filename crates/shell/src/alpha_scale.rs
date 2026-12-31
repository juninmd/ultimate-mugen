use std::cell::Cell;

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
}

struct Restore(f32);

impl Drop for Restore {
    fn drop(&mut self) {
        SCALE.with(|cell| cell.set(self.0));
    }
}

pub fn current() -> f32 {
    SCALE.with(Cell::get)
}

pub fn with<T>(scale: f32, draw: impl FnOnce() -> T) -> T {
    let previous = SCALE.with(|cell| cell.replace(scale.clamp(0.0, 1.0)));
    let _restore = Restore(previous);
    draw()
}

pub(crate) fn apply(mut rgba: [f32; 4]) -> [f32; 4] {
    rgba[3] *= SCALE.with(Cell::get);
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_exposes_scale_and_restores_it() {
        assert_eq!(current(), 1.0);
        let seen = with(0.3, current);
        assert_eq!(seen, 0.3);
        assert_eq!(current(), 1.0);
    }

    #[test]
    fn with_clamps_and_nests() {
        with(0.5, || {
            let inner = with(2.0, current);
            assert_eq!(inner, 1.0);
            assert_eq!(current(), 0.5);
            assert_eq!(with(0.3, || apply([1.0, 1.0, 1.0, 1.0]))[3], 0.3);
            assert_eq!(current(), 0.5);
        });
    }

    #[test]
    fn panic_unwind_restores_previous_scale() {
        let result = std::panic::catch_unwind(|| {
            with(0.4, || {
                let _ = with(0.2, || panic!("boom"));
            });
        });
        assert!(result.is_err());
        assert_eq!(current(), 1.0);
    }
}
