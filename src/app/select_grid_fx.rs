use std::cell::Cell;

use super::*;

const INTRO_SECONDS: f32 = 0.45;
const INTRO_STAGGER: f32 = 0.035;
const REOPEN_GAP: f32 = 0.3;
const SHEEN_SECONDS: f32 = 0.4;
const TRAIL_LEN: usize = 4;
const POP_SCALE: f32 = 0.2;
const POP_SECONDS: f32 = 0.3;

type Trail = [[(f32, f32); TRAIL_LEN]; 2];

thread_local! {
    static OPENED: Cell<f32> = const { Cell::new(f32::NEG_INFINITY) };
    static LAST_FRAME: Cell<f32> = const { Cell::new(f32::NEG_INFINITY) };
    static LANDED: Cell<[f32; 2]> = const { Cell::new([f32::NEG_INFINITY; 2]) };
    static LAST_CELL: Cell<[usize; 2]> = const { Cell::new([usize::MAX; 2]) };
    static TRAIL: Cell<Trail> = const { Cell::new([[(-1.0, -1.0); TRAIL_LEN]; 2]) };
}

fn reveal(age: f32, row: usize, col: usize) -> f32 {
    let delay = (row + col) as f32 * INTRO_STAGGER;
    let k = ((age - delay) / INTRO_SECONDS).clamp(0.0, 1.0);
    1.0 - (1.0 - k).powi(3)
}

fn pop_amount(age: f32) -> f32 {
    let k = (age / POP_SECONDS).clamp(0.0, 1.0);
    let c = 2.2;
    1.0 + (c + 1.0) * (k - 1.0).powi(3) + c * (k - 1.0).powi(2)
}

fn sheen_position(age: f32) -> Option<f32> {
    let k = age / SHEEN_SECONDS;
    (0.0..1.0).contains(&k).then_some(k)
}

impl App {
    pub(super) fn select_pop(
        &self,
        side: Option<usize>,
        rect: (f32, f32, f32, f32),
    ) -> (f32, f32, f32, f32) {
        let Some(side) = side else {
            return rect;
        };
        if self.settings.impact == 0 {
            return rect;
        }
        let age = self.ui.t - LANDED.with(|l| l.get()[side.min(1)]);
        let grow = POP_SCALE * pop_amount(age);
        let (x, y, w, h) = rect;
        (
            x - w * grow / 2.0,
            y - h * grow / 2.0,
            w * (1.0 + grow),
            h * (1.0 + grow),
        )
    }

    pub(super) fn select_fx_frame(&self) {
        let now = self.ui.t;
        if now - LAST_FRAME.with(Cell::get) > REOPEN_GAP {
            OPENED.with(|o| o.set(now));
        }
        LAST_FRAME.with(|l| l.set(now));
    }

    pub(super) fn select_fx_note_cursor(&self, side: usize, cell: usize) {
        let side = side.min(1);
        LAST_CELL.with(|c| {
            let mut v = c.get();
            if v[side] != cell {
                v[side] = cell;
                c.set(v);
                LANDED.with(|l| {
                    let mut t = l.get();
                    t[side] = self.ui.t;
                    l.set(t);
                });
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn select_fx_tile(
        &self,
        row: usize,
        col: usize,
        rect: (f32, f32, f32, f32),
        focus: Option<(usize, Color)>,
        cursor: [(usize, usize); 2],
        active: [bool; 2],
    ) {
        if self.settings.impact == 0 {
            return;
        }
        let (x, y, w, h) = rect;
        let shown = reveal(self.ui.t - OPENED.with(Cell::get), row, col);
        if shown < 1.0 {
            self.ui.rect(
                x,
                y,
                w,
                h,
                Color::new(0.02, 0.03, 0.08, 0.92 * (1.0 - shown)),
            );
        }
        for side in 0..2 {
            if !active[side] {
                continue;
            }
            let (cr, cc) = cursor[side];
            if (cr == row) != (cc == col) {
                self.ui.rect(x, y, w, h, Color::new(1.0, 1.0, 1.0, 0.08));
            }
        }
        let Some((side, accent)) = focus else {
            return;
        };
        self.ui.rect(x, y + h - 18.0, w, 18.0, alpha(accent, 0.45));
        self.ui.rect(x, y + h - 2.0, w, 2.0, accent);
        let age = self.ui.t - LANDED.with(|l| l.get()[side.min(1)]);
        if let Some(k) = sheen_position(age) {
            let band = w * 0.35;
            let bx = x - band + (w + band * 2.0) * k;
            let (x0, x1) = (bx.max(x), (bx + band).min(x + w));
            if x1 > x0 {
                self.ui.rect(
                    x0,
                    y,
                    x1 - x0,
                    h,
                    Color::new(1.0, 1.0, 1.0, 0.28 * (1.0 - k)),
                );
            }
        }
    }

    pub(super) fn select_fx_trail(
        &self,
        side: usize,
        pos: (f32, f32),
        size: (f32, f32),
        tint: Color,
    ) {
        if self.settings.impact == 0 {
            return;
        }
        let side = side.min(1);
        let mut all = TRAIL.with(Cell::get);
        let ring = &mut all[side];
        if ring[0] == (-1.0, -1.0) {
            *ring = [pos; TRAIL_LEN];
        }
        let moved = (ring[0].0 - pos.0).abs() + (ring[0].1 - pos.1).abs() > 1.0;
        if moved {
            ring.rotate_right(1);
            ring[0] = pos;
        } else {
            ring[0] = pos;
        }
        TRAIL.with(|t| t.set(all));
        for (n, (gx, gy)) in all[side].iter().enumerate().skip(1) {
            let fade = 1.0 - n as f32 / TRAIL_LEN as f32;
            let gap = (gx - pos.0).abs() + (gy - pos.1).abs();
            if gap < 4.0 {
                continue;
            }
            self.ui
                .rect_lines(*gx, *gy, size.0, size.1, 2.0, alpha(tint, 0.35 * fade));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_waves_from_the_top_left_corner() {
        assert!(reveal(0.2, 0, 0) > reveal(0.2, 2, 3));
        assert_eq!(reveal(0.0, 0, 0), 0.0);
        assert_eq!(reveal(5.0, 4, 5), 1.0);
    }

    #[test]
    fn pop_overshoots_then_settles_at_one() {
        assert_eq!(pop_amount(0.0), 0.0);
        assert!(pop_amount(POP_SECONDS * 0.6) > 1.0);
        assert_eq!(pop_amount(POP_SECONDS * 3.0), 1.0);
    }

    #[test]
    fn sheen_runs_only_after_landing() {
        assert!(sheen_position(0.1).is_some());
        assert!(sheen_position(SHEEN_SECONDS + 0.1).is_none());
        assert!(sheen_position(-1.0).is_none());
    }
}
