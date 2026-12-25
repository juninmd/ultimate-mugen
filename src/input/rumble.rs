use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn scaled(enabled: bool, strong: f32, weak: f32) -> Option<(f32, f32)> {
    enabled.then(|| (strong.clamp(0.0, 1.0), weak.clamp(0.0, 1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabling_rumble_drops_every_pulse() {
        assert_eq!(scaled(false, 1.0, 0.5), None);
        assert_eq!(scaled(false, 0.0, 0.0), None);
    }

    #[test]
    fn enabling_rumble_keeps_and_clamps_strengths() {
        assert_eq!(scaled(true, 2.0, -1.0), Some((1.0, 0.0)));
        assert_eq!(scaled(true, 0.4, 0.2), Some((0.4, 0.2)));
    }
}
