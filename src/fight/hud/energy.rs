use super::slant::{self, Plate};
use crate::gfx::*;
use crate::poly;

const SEGMENTS: usize = 3;
const GAP: f32 = 2.2;
const STRIPE_PITCH: f32 = 4.6;

pub(super) struct EnergyFx {
    prev: [f32; 2],
    rise: [f32; 2],
    flash: [f32; 2],
    lvl: [i32; 2],
}

pub(super) struct Cell<'a, P: Fn(f32, f32) -> Vec2> {
    pub p: &'a P,
    pub s: f32,
    pub gt: f32,
    pub side: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub power: f32,
    pub colors: [Color; 4],
}

impl Default for EnergyFx {
    fn default() -> Self {
        Self {
            prev: [-1.0; 2],
            rise: [0.0; 2],
            flash: [0.0; 2],
            lvl: [0; 2],
        }
    }
}

impl EnergyFx {
    pub(super) fn track(&mut self, side: usize, power: f32) {
        let side = side.min(1);
        let up = if power > self.prev[side] + 0.05 {
            1.0
        } else {
            0.0
        };
        self.rise[side] += (up - self.rise[side]) * 0.12;
        let lvl = (power / 1000.0).floor() as i32;
        if self.prev[side] >= 0.0 && lvl > self.lvl[side] {
            self.flash[side] = 1.0;
        }
        self.flash[side] = (self.flash[side] - 0.03).max(0.0);
        self.lvl[side] = lvl;
        self.prev[side] = power;
    }

    pub(super) fn draw<P: Fn(f32, f32) -> Vec2>(&self, c: &Cell<P>) {
        let side = c.side.min(1);
        let (s, gt, h) = (c.s, c.gt, c.h);
        let p = c.p;
        let lvl = (c.power / 1000.0).floor() as i32;
        let charging = self.rise[side];
        let flash = self.flash[side];
        let pulse = 0.5 + 0.5 * (gt * 7.0).sin();
        let dir = if side == 0 { 1.0 } else { -1.0 };
        let cell = |x: f32, w: f32| slant::quad(p, side, x, c.y, w, h);
        let seg = ((c.w - GAP * (SEGMENTS as f32 - 1.0)) / SEGMENTS as f32).max(4.0);
        slant::plate(
            p,
            s,
            side,
            &Plate {
                x: c.x,
                y: c.y,
                w: c.w,
                h,
                rim: 0.7,
                accent: WHITE,
            },
        );
        for i in 0..SEGMENTS {
            let sx = if side == 0 {
                c.x + i as f32 * (seg + GAP)
            } else {
                c.x + c.w - (i as f32 + 1.0) * seg - i as f32 * GAP
            };
            let col = c.colors[i.min(3)];
            let fr = if lvl >= SEGMENTS as i32 {
                1.0
            } else {
                (c.power / 1000.0 - i as f32).clamp(0.0, 1.0)
            };
            let full = fr >= 0.999;
            poly::grad_v(
                &cell(sx, seg),
                Color::new(0.02, 0.03, 0.08, 0.9),
                Color::new(0.04, 0.05, 0.1, 0.82),
            );
            if full {
                poly::solid(
                    &slant::grown(p, side, sx, c.y, seg, h, 0.9),
                    poly::with_a(col, 0.1 + 0.08 * pulse + 0.3 * flash),
                );
            }
            if fr > 0.01 {
                let fw = (seg * fr).max(0.5);
                let fx = if side == 0 { sx } else { sx + seg - fw };
                let body = cell(fx, fw);
                poly::grad_v(&body, poly::shade(col, 1.6), poly::shade(col, 0.5));
                poly::grad_v(
                    &slant::quad(
                        p,
                        side,
                        fx + slant::lean(side) * h * 0.6,
                        c.y + 0.3,
                        fw,
                        h * 0.36,
                    ),
                    Color::new(1.0, 1.0, 1.0, 0.55),
                    Color::new(1.0, 1.0, 1.0, 0.0),
                );
                let speed = 7.0 + 26.0 * charging;
                let base = (gt * speed).rem_euclid(STRIPE_PITCH);
                let n = (fw / STRIPE_PITCH) as i32 + 2;
                let (lo, hi) = (fx, fx + fw);
                for k in 0..n {
                    let x0 = fx - STRIPE_PITCH + k as f32 * STRIPE_PITCH + dir * base;
                    let (from, to) = (x0.max(lo), (x0 + 1.8).min(hi));
                    if to - from > 0.3 {
                        poly::solid(
                            &cell(from, to - from),
                            Color::new(1.0, 1.0, 1.0, 0.12 + 0.1 * charging),
                        );
                    }
                }
                if !full {
                    let ex = if side == 0 { fx + fw } else { fx };
                    let a = (0.5 + 0.4 * pulse + 0.4 * charging).min(1.0);
                    poly::solid(
                        &slant::quad(p, side, ex - 0.5, c.y - 0.4, 1.0, h + 0.8),
                        Color::new(1.0, 1.0, 1.0, a),
                    );
                    if charging > 0.25 {
                        super::energy_art::draw_spark(
                            p(ex, c.y + h * 0.5),
                            s,
                            gt,
                            Color::new(1.0, 1.0, 1.0, (0.65 + 0.35 * pulse) * charging),
                        );
                    }
                } else if flash > 0.05 || lvl >= SEGMENTS as i32 {
                    let tip_x = if side == 0 { sx + seg - 1.5 } else { sx + 1.5 };
                    super::energy_art::draw_spark(
                        p(tip_x, c.y + h * 0.5),
                        s * 0.85,
                        gt + i as f32 * 0.3,
                        Color::new(
                            1.0,
                            0.96,
                            0.78,
                            (0.45 + 0.35 * pulse + 0.4 * flash).min(1.0),
                        ),
                    );
                }
            }
            if flash > 0.0 && lvl as usize == i + 1 {
                poly::solid(&cell(sx, seg), Color::new(1.0, 1.0, 1.0, 0.7 * flash));
            }
        }
    }
}
