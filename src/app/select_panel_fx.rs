use std::cell::Cell;

use super::*;

const SLIDE_SECONDS: f32 = 0.35;
const SLIDE_DISTANCE: f32 = 46.0;

thread_local! {
    static SHOWN: Cell<[usize; 2]> = const { Cell::new([usize::MAX; 2]) };
    static CHANGED: Cell<[f32; 2]> = const { Cell::new([f32::NEG_INFINITY; 2]) };
}

fn slide_offset(age: f32) -> f32 {
    let k = (age / SLIDE_SECONDS).clamp(0.0, 1.0);
    (1.0 - k).powi(3)
}

fn dots(t: f32) -> usize {
    (t * 2.5) as usize % 4
}

impl App {
    pub(super) fn select_panel_note(&self, side: usize, i: usize) {
        let side = side.min(1);
        SHOWN.with(|s| {
            let mut v = s.get();
            if v[side] != i {
                v[side] = i;
                s.set(v);
                CHANGED.with(|c| {
                    let mut t = c.get();
                    t[side] = self.ui.t;
                    c.set(t);
                });
            }
        });
    }

    pub(super) fn select_name_slide(&self, side: usize) -> f32 {
        if self.settings.impact == 0 {
            return 0.0;
        }
        let age = self.ui.t - CHANGED.with(|c| c.get()[side.min(1)]);
        slide_offset(age) * SLIDE_DISTANCE * if side == 0 { -1.0 } else { 1.0 }
    }

    pub(super) fn select_waiting_label(&self, base: &str) -> String {
        format!("{base}{}", ".".repeat(dots(self.ui.t)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_settles_at_zero() {
        assert_eq!(slide_offset(0.0), 1.0);
        assert_eq!(slide_offset(SLIDE_SECONDS * 2.0), 0.0);
        assert!(slide_offset(0.1) > slide_offset(0.2));
    }

    #[test]
    fn waiting_dots_cycle_through_four_states() {
        let seen: std::collections::HashSet<usize> =
            (0..40).map(|n| dots(n as f32 * 0.1)).collect();
        assert_eq!(seen.len(), 4);
    }
}
