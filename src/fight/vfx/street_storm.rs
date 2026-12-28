use super::Vfx;
use crate::gfx::*;
use crate::poly;

const DROPS: usize = 170;
const SPLASHES: usize = 26;
const LEAVES: usize = 60;
const GUSTS: usize = 22;
const FAINT: f32 = 0.03;
const WATER: [f32; 3] = [0.8, 0.9, 1.0];
const FOLIAGE: [[f32; 3]; 3] = [[0.5, 0.72, 0.3], [0.86, 0.66, 0.26], [0.72, 0.42, 0.24]];

fn hash(i: usize, k: f32) -> f32 {
    ((i as f32 * 12.9898 + k * 78.233).sin() * 43_758.547)
        .fract()
        .abs()
}

fn ink([r, g, b]: [f32; 3], a: f32) -> Color {
    Color::new(r, g, b, a)
}

impl Vfx {
    pub fn draw_sky(&self, gain: f32) {
        self.draw_weather(gain);
        let gain = gain.min(1.0);
        let (wet, gale) = (self.street.gloom * gain, self.street.gale * gain);
        if wet > FAINT {
            self.downpour(wet);
        }
        if gale > FAINT {
            self.leaves_in_the_wind(gale);
        }
    }

    fn downpour(&self, wet: f32) {
        let (w, h) = (screen_width(), screen_height());
        let u = h / 720.0;
        set_blend(GfxBlend::Alpha);
        for i in 0..DROPS {
            let near = hash(i, 3.0);
            let len = (28.0 + near * 46.0) * u;
            let fall = hash(i, 2.0) * h + self.clock * (1100.0 + near * 700.0) * u;
            let y = fall % (h + len) - len;
            let x = hash(i, 1.0) * (w + 160.0 * u) - y * 0.2;
            let color = ink(WATER, wet * (0.34 + near * 0.42));
            draw_line(x, y, x - len * 0.2, y + len, (1.4 + near * 1.8) * u, color);
        }
        for i in 0..SPLASHES {
            let phase = (self.clock * (1.6 + hash(i, 4.0)) + hash(i, 5.0)).fract();
            let (x, y) = (hash(i, 6.0) * w, h * (0.74 + hash(i, 7.0) * 0.24));
            let wide = (2.0 + phase * 9.0) * u;
            let color = ink(WATER, wet * (1.0 - phase) * 0.8);
            for side in [-1.0, 1.0] {
                let (from, to) = (x + side * wide * 0.4, x + side * wide);
                draw_line(from, y, to, y - wide * 0.7, 1.6 * u, color);
            }
        }
    }

    fn leaves_in_the_wind(&self, gale: f32) {
        let (w, h) = (screen_width(), screen_height());
        let u = h / 720.0;
        let way = if self.street.way < 0.0 { -1.0 } else { 1.0 };
        let across = |gone: f32, span: f32| {
            let x = gone.rem_euclid(w + span * 2.0) - span;
            if way > 0.0 {
                x
            } else {
                w - x
            }
        };
        set_blend(GfxBlend::Alpha);
        for i in 0..GUSTS {
            let near = hash(i, 12.0);
            let len = (90.0 + near * 190.0) * u;
            let gone = hash(i, 13.0) * (w + len * 2.0) + self.clock * (700.0 + near * 600.0) * u;
            let (x, y) = (across(gone, len), hash(i, 11.0) * h * 0.9);
            let color = ink([1.0, 0.98, 0.92], gale * (0.22 + near * 0.3));
            draw_line(
                x,
                y,
                x - way * len,
                y + len * 0.04,
                (1.4 + near * 1.6) * u,
                color,
            );
        }
        for i in 0..LEAVES {
            let near = hash(i, 8.0);
            let gone = hash(i, 9.0) * (w + 60.0) + self.clock * (260.0 + near * 420.0) * u;
            let sway = (self.clock * (2.0 + near * 3.0) + i as f32).sin();
            let (x, y) = (
                across(gone, 30.0),
                hash(i, 10.0) * h * 0.92 + sway * 26.0 * u,
            );
            let (long, thin) = (
                (8.0 + near * 9.0) * u,
                (3.0 + near * 3.6) * u * sway.abs().max(0.3),
            );
            let (s, c) = (self.clock * (3.0 + near * 4.0) * way + i as f32).sin_cos();
            let at = |dx: f32, dy: f32| vec2(x + dx * c - dy * s, y + dx * s + dy * c);
            let shape = [at(-long, 0.0), at(0.0, -thin), at(long, 0.0), at(0.0, thin)];
            poly::solid(&shape, ink(FOLIAGE[i % FOLIAGE.len()], gale * 0.92));
        }
    }
}
