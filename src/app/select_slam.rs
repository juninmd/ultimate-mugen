use std::cell::Cell;

use super::*;

const SECONDS: f32 = 1.1;
const ENTER: f32 = 0.18;
const BAND_Y: f32 = 292.0;
const BAND_H: f32 = 132.0;

thread_local! {
    static LOCKED: Cell<[(f32, usize); 2]> = const { Cell::new([(f32::NEG_INFINITY, 0); 2]) };
}

fn enter_progress(age: f32) -> f32 {
    let k = (age / ENTER).clamp(0.0, 1.0);
    1.0 - (1.0 - k).powi(3)
}

fn visibility(age: f32) -> f32 {
    if !(0.0..SECONDS).contains(&age) {
        return 0.0;
    }
    let tail = ((SECONDS - age) / 0.3).clamp(0.0, 1.0);
    tail * tail
}

impl App {
    pub(super) fn select_slam_start(&self, side: usize, i: usize) {
        LOCKED.with(|l| {
            let mut v = l.get();
            v[side.min(1)] = (self.ui.t, i);
            l.set(v);
        });
    }

    pub(super) fn select_slam_draw(&self) {
        if self.settings.impact == 0 {
            return;
        }
        for side in 0..2 {
            let (start, i) = LOCKED.with(|l| l.get()[side]);
            let age = self.ui.t - start;
            let shown = visibility(age);
            if shown <= 0.0 || i >= self.names_up.len() {
                continue;
            }
            let tint = rgb(self.reg.chars[i].color);
            let accent = if side == 0 {
                hex("#3fa9ff")
            } else {
                hex("#ff4d6d")
            };
            let slide = (1.0 - enter_progress(age)) * if side == 0 { -VW } else { VW };
            let flash = (1.0 - age / 0.2).max(0.0);
            if flash > 0.0 {
                self.ui
                    .rect(0.0, 0.0, VW, 720.0, Color::new(1.0, 1.0, 1.0, 0.4 * flash));
            }
            let skew = 70.0;
            let pts = crate::poly::slanted(slide - 40.0, BAND_Y, VW + 80.0, BAND_H, skew)
                .into_iter()
                .map(|p| vec2(self.ui.x(p.x), self.ui.y(p.y)))
                .collect::<Vec<_>>();
            crate::poly::grad_h(&pts, alpha(tint, 0.92 * shown), alpha(accent, 0.92 * shown));
            let edge = |y: f32| {
                self.ui.rect(slide, y, VW, 4.0, alpha(WHITE, 0.9 * shown));
            };
            edge(BAND_Y - 2.0);
            edge(BAND_Y + BAND_H - 2.0);
            let name = self.names_up[i].as_str();
            let size = if name.chars().count() > 14 {
                64.0
            } else {
                92.0
            };
            let x = if side == 0 { 70.0 } else { VW - 70.0 };
            let align = if side == 0 { Align::Left } else { Align::Right };
            self.ui.text_bold(
                name,
                x + slide,
                BAND_Y + 96.0,
                size,
                alpha(WHITE, shown),
                alpha(BLACK, shown),
                align,
            );
            let tag = if side == 0 { "P1" } else { "P2" };
            self.ui.text(
                tag,
                x + slide,
                BAND_Y + 28.0,
                26.0,
                alpha(accent, shown),
                align,
                true,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_slides_in_then_fades_out() {
        assert_eq!(enter_progress(0.0), 0.0);
        assert_eq!(enter_progress(ENTER * 2.0), 1.0);
        assert_eq!(visibility(0.2), 1.0);
        assert_eq!(visibility(SECONDS + 0.1), 0.0);
        assert_eq!(visibility(-1.0), 0.0);
    }
}
