use std::cell::Cell;

use super::*;

const PARTICLES: usize = 16;
const RAYS: usize = 10;
const RAY_WIDTH: f32 = 0.09;
const SLIDE_SECONDS: f32 = 0.35;
const SLIDE_DISTANCE: f32 = 46.0;

thread_local! {
    static SHOWN: Cell<[usize; 2]> = const { Cell::new([usize::MAX; 2]) };
    static CHANGED: Cell<[f32; 2]> = const { Cell::new([f32::NEG_INFINITY; 2]) };
}

fn unit(seed: usize, salt: usize) -> f32 {
    let h = (seed.wrapping_mul(2654435761) ^ salt.wrapping_mul(40503)) % 1000;
    h as f32 / 1000.0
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

    pub(super) fn select_panel_back(
        &self,
        rect: (f32, f32, f32, f32),
        tint: Color,
        name: &str,
        seed: usize,
    ) {
        let (px, py, pw, ph) = rect;
        let beam = alpha(tint, 0.16);
        let (cx, top) = (px + pw / 2.0, py + 3.0);
        crate::poly::grad_v(
            &[
                vec2(self.ui.x(cx - 30.0), self.ui.y(top)),
                vec2(self.ui.x(cx + 30.0), self.ui.y(top)),
                vec2(self.ui.x(cx + 130.0), self.ui.y(py + ph - 94.0)),
                vec2(self.ui.x(cx - 130.0), self.ui.y(py + ph - 94.0)),
            ],
            beam,
            alpha(tint, 0.0),
        );
        self.select_rays(rect, tint);
        let word = name.split_whitespace().next().unwrap_or("");
        let size = (pw * 1.5 / word.chars().count().max(1) as f32).min(86.0);
        let s = self.ui.s;
        set_scissor(Some((
            self.ui.x(px) as i32,
            self.ui.y(py) as i32,
            (pw * s) as i32,
            ((ph - 94.0) * s) as i32,
        )));
        self.ui.text(
            word,
            cx,
            py + 250.0,
            size,
            alpha(tint, 0.14),
            Align::Center,
            true,
        );
        set_scissor(None);
        if self.settings.impact == 0 {
            return;
        }
        for n in 0..PARTICLES {
            let speed = 14.0 + 26.0 * unit(seed + n, 1);
            let life = (self.ui.t * speed / 400.0 + unit(seed + n, 2)).fract();
            let x = px + 8.0 + (pw - 24.0) * unit(seed + n, 3) + 6.0 * (self.ui.t + n as f32).sin();
            let y = py + ph - 100.0 - (ph - 140.0) * life;
            let size = 2.0 + 2.5 * unit(seed + n, 4);
            self.ui.rect(
                x,
                y,
                size,
                size,
                alpha(tint, 0.55 * (1.0 - life) * life.min(0.25) * 4.0),
            );
        }
    }

    fn select_rays(&self, rect: (f32, f32, f32, f32), tint: Color) {
        let (px, py, pw, ph) = rect;
        let s = self.ui.s;
        set_scissor(Some((
            self.ui.x(px) as i32,
            self.ui.y(py + 4.0) as i32,
            (pw * s) as i32,
            ((ph - 98.0) * s) as i32,
        )));
        let (ox, oy) = (px + pw / 2.0, py + 330.0);
        let spin = if self.settings.impact == 0 {
            0.0
        } else {
            self.ui.t * 0.35
        };
        for n in 0..RAYS {
            let a = spin + n as f32 * std::f32::consts::TAU / RAYS as f32;
            let (l, r) = (a - RAY_WIDTH, a + RAY_WIDTH);
            let far = 520.0;
            let pts = [
                vec2(self.ui.x(ox), self.ui.y(oy)),
                vec2(self.ui.x(ox + far * l.cos()), self.ui.y(oy + far * l.sin())),
                vec2(self.ui.x(ox + far * r.cos()), self.ui.y(oy + far * r.sin())),
            ];
            let centre = vec2(self.ui.x(ox), self.ui.y(oy));
            crate::poly::fill(&pts, |p| {
                alpha(
                    tint,
                    (0.4 * (1.0 - p.distance(centre) / (far * s))).max(0.0),
                )
            });
        }
        set_scissor(None);
    }

    pub(super) fn select_panel_front(
        &self,
        rect: (f32, f32, f32, f32),
        tint: Color,
        accent: Color,
        locked: bool,
    ) {
        let (px, py, pw, ph) = rect;
        crate::poly::grad_h(
            &[
                vec2(self.ui.x(px), self.ui.y(py + 3.0)),
                vec2(self.ui.x(px + pw), self.ui.y(py + 3.0)),
                vec2(self.ui.x(px + pw), self.ui.y(py + 7.0)),
                vec2(self.ui.x(px), self.ui.y(py + 7.0)),
            ],
            alpha(accent, 0.9),
            alpha(tint, 0.9),
        );
        if locked {
            let pulse = 0.5 + 0.5 * (self.ui.t * 6.0).sin();
            self.ui.rect_lines(
                px,
                py,
                pw,
                ph,
                3.0,
                Color::new(1.0, 0.8, 0.2, 0.55 + 0.4 * pulse),
            );
        }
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

    #[test]
    fn particle_seed_stays_in_unit_range() {
        assert!((0..500).all(|n| (0.0..1.0).contains(&unit(n, 3))));
    }
}
