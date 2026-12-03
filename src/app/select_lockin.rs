use super::*;
use std::cell::Cell;

const SECONDS: f32 = 0.5;

thread_local! {
    static STARTED: Cell<[f32; 2]> = const { Cell::new([f32::NEG_INFINITY; 2]) };
}

fn progress(started: f32, now: f32) -> Option<f32> {
    let k = (now - started) / SECONDS;
    (0.0..1.0).contains(&k).then_some(k)
}

impl App {
    pub(super) fn lock_in(&mut self, side: usize, i: usize) {
        self.audio.sfx("lockin");
        self.select_slam_start(side, i);
        let now = self.ui.t;
        STARTED.with(|s| {
            let mut v = s.get();
            v[side.min(1)] = now;
            s.set(v);
        });
    }

    pub(super) fn lock_in_draw(&self, side: usize, x: f32, y: f32, w: f32, h: f32, tint: Color) {
        if self.settings.impact == 0 {
            return;
        }
        let Some(k) = STARTED.with(|s| progress(s.get()[side.min(1)], self.ui.t)) else {
            return;
        };
        let fade = (1.0 - k) * (1.0 - k);
        self.ui.rect(x, y, w, h, Color::new(1.0, 1.0, 1.0, 0.55 * fade));
        let grow = 4.0 + 26.0 * (1.0 - (1.0 - k).powi(3));
        let c = Color::new(tint.r, tint.g, tint.b, fade);
        let (rx, ry, rw, rh, t) = (x - grow, y - grow, w + 2.0 * grow, h + 2.0 * grow, 3.0);
        self.ui.rect(rx, ry, rw, t, c);
        self.ui.rect(rx, ry + rh - t, rw, t, c);
        self.ui.rect(rx, ry, t, rh, c);
        self.ui.rect(rx + rw - t, ry, t, rh, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_runs_only_inside_its_window() {
        assert!(progress(1.0, 1.1).is_some());
        assert!(progress(1.0, 1.0 + SECONDS + 0.01).is_none());
        assert!(progress(f32::NEG_INFINITY, 5.0).is_none());
        assert!(progress(2.0, 1.0).is_none());
    }
}
