use super::set::{ramp, Set, Stand};
use super::strokes::{dashes, puff};
use crate::fight::vfx::awakening::pen::hash;
use crate::fight::vfx::quality;
use crate::gfx::*;

pub(super) const LENGTH: f32 = 2.3;
const FIRST: f32 = 0.55;
const ROWS: [(f32, f32, f32, usize); 4] = [
    (420.0, 128.0, 116.0, 11),
    (468.0, 176.0, 150.0, 9),
    (532.0, 240.0, 200.0, 7),
    (616.0, 330.0, 290.0, 5),
];
const SMOKE: [f32; 3] = [0.94, 0.96, 1.0];

fn arrival(row: usize, column: usize) -> f32 {
    FIRST + (ROWS.len() - 1 - row) as f32 * 0.2 + hash((row * 31 + column * 7) as u32) * 0.24
}

pub(super) fn draw(set: &mut Set) {
    set.sky([0.02, 0.03, 0.12], [0.1, 0.17, 0.42], [0.95, 0.5, 0.18]);
    let (t, half) = (set.t, set.half_wide());
    set.light(1.0, |pen| {
        pen.disc(
            vec2(250.0, 210.0),
            vec2(330.0, 330.0),
            [[0.5, 0.62, 1.0]; 2],
            [0.5, 0.0],
        );
        pen.disc(
            vec2(250.0, 210.0),
            vec2(96.0, 96.0),
            [[0.95, 0.97, 1.0], [0.8, 0.88, 1.0]],
            [0.95, 0.8],
        );
    });
    set.ink(1.0, |pen| {
        pen.quad(
            [
                vec2(-half, 405.0),
                vec2(half, 405.0),
                vec2(half, 760.0),
                vec2(-half, 760.0),
            ],
            [
                [0.1, 0.08, 0.16],
                [0.1, 0.08, 0.16],
                [0.03, 0.02, 0.06],
                [0.03, 0.02, 0.06],
            ],
            [1.0; 4],
        )
    });
    let star = set.star;
    if t < FIRST {
        let near = 1.0 + 0.12 * ramp(t, 0.0, FIRST);
        set.light(1.0, |pen| {
            dashes(pen, [60.0, 660.0], half, 22, t, [1.0, 0.62, 0.25], 0.35)
        });
        let (stand, _) = set.close_up(
            star,
            Stand {
                phase: 0.1,
                at: Vec2::ZERO,
                tall: 700.0 * near,
                turned: false,
            },
            120.0,
        );
        set.show(star, &stand, WHITE, Some(([1.0, 0.6, 0.2], 0.7)));
        seal(set, ramp(t, 0.12, 0.3) * (1.0 - ramp(t, 0.45, FIRST)));
        return;
    }
    let mut smoke = Vec::with_capacity(ROWS.iter().map(|row| row.3).sum());
    for (row, &(y, tall, gap, count)) in ROWS.iter().enumerate() {
        let depth = row as f32 / (ROWS.len() - 1) as f32;
        for column in 0..quality::count(count) {
            let since = t - arrival(row, column);
            let shift = column as f32 - (count - 1) as f32 * 0.5;
            let hero = row == ROWS.len() - 1 && column == count / 2;
            let at = vec2(
                shift * gap
                    + if row % 2 == 0 {
                        gap * 0.12
                    } else {
                        -gap * 0.12
                    } * f32::from(u8::from(!hero)),
                y,
            );
            if !hero {
                smoke.push((
                    at - vec2(0.0, tall * 0.45),
                    tall * 0.62,
                    since / 0.6,
                    row * 16 + column,
                ));
            }
            if since < 0.03 && !hero {
                continue;
            }
            let shade = 0.42 + 0.58 * depth;
            let hop = if hero {
                0.0
            } else {
                26.0 * depth.max(0.3) * (1.0 - ramp(since, 0.0, 0.16))
            };
            let phase =
                (0.35 + 0.65 * hash((row * 17 + column) as u32) + (t - FIRST) * 0.18).fract();
            let turned = !hero && shift > 0.0;
            set.shadow(at, tall * 0.34);
            set.show(
                star,
                &Stand {
                    phase,
                    at: at - vec2(0.0, hop),
                    tall,
                    turned,
                },
                Color::new(shade, shade, shade * 1.04, 1.0),
                None,
            );
        }
        set.ink(1.0, |pen| {
            for (at, size, age, seed) in smoke.drain(..) {
                puff(pen, at, size, age, seed, SMOKE);
            }
        });
    }
    set.flash(FIRST, 0.22, SMOKE);
}

fn seal(set: &Set, k: f32) {
    set.light(k, |pen| {
        let center = vec2(0.0, 330.0);
        let r = 250.0 - 40.0 * k;
        pen.ring(center, r, 7.0, [1.0, 0.7, 0.3], 0.8);
        pen.ring(center, r * 0.86, 2.5, [1.0, 0.86, 0.5], 0.7);
        for i in 0..12 {
            let angle = i as f32 * std::f32::consts::TAU / 12.0 + set.t * 1.4;
            let (sin, cos) = angle.sin_cos();
            let out = vec2(cos, sin);
            pen.stroke(
                center + out * r * 0.88,
                center + out * r * 0.98,
                [12.0, 5.0],
                [1.0, 0.75, 0.35],
                [0.9, 0.5],
            );
        }
    });
}
