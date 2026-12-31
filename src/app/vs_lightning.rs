use super::vs_epic::hash;
use super::*;
use std::f32::consts::TAU;

pub(super) const VS_AT: (f32, f32) = (640.0, 210.0);
const SPARKS: u32 = 12;
const REACHES: u32 = 6;
const JOINTS: usize = 16;

fn settle(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

struct Strike {
    seed: u32,
    glow: f32,
}

fn strike(id: u32, since: f32, period: f32, lit: f32) -> Option<Strike> {
    let clock = since / period + hash(id * 71 + 5);
    let (turn, phase) = (clock.floor(), clock.fract());
    let seed = id * 977 + turn as u32 * 131;
    let flicker = 0.55 + 0.45 * hash(seed + (phase * 9.0) as u32);
    (phase < lit).then(|| Strike {
        seed,
        glow: (1.0 - phase / lit) * flicker,
    })
}

fn jagged(from: Vec2, to: Vec2, seed: u32, sway: f32) -> [Vec2; JOINTS + 1] {
    let along = to - from;
    let side = vec2(-along.y, along.x);
    std::array::from_fn(|i| {
        let at = i as f32 / JOINTS as f32;
        let wave = |step: usize| {
            let (knot, rest) = (i / step, (i % step) as f32 / step as f32);
            let key = |knot: usize| hash(seed + (step * 101 + knot * 53) as u32) - 0.5;
            key(knot) + (key(knot + 1) - key(knot)) * rest
        };
        let bend = (at * (1.0 - at) * 4.0).sqrt() * (wave(5) + 0.45 * wave(2) + 0.25 * wave(1));
        from + along * at + side * (bend * sway)
    })
}

fn bolt(points: &[Vec2], width: f32, color: Color, a: f32) {
    let last = points.len().max(2) as f32 - 1.0;
    for (i, pair) in points.windows(2).enumerate() {
        let thin = 1.0 - 0.75 * i as f32 / last;
        for (wide, strength, tint) in [(9.0, 0.07, color), (4.0, 0.22, color), (1.1, 0.85, WHITE)] {
            draw_line(
                pair[0].x,
                pair[0].y,
                pair[1].x,
                pair[1].y,
                width * wide * thin,
                alpha(tint, strength * a * thin),
            );
        }
    }
}

impl App {
    pub(super) fn vs_lightning(&self, size: f32, since: f32, cols: [Color; 2]) {
        let gain = size.min(1.0) * self.g.fx_gain.min(1.0);
        if gain <= 0.0 || since <= 0.0 {
            return;
        }
        let (center, unit) = (self.sp(VS_AT.0, VS_AT.1), self.ui.s);
        let ray = |angle: f32, r: f32| center + vec2(angle.cos(), angle.sin()) * r * unit;
        let tint =
            |x: f32| crate::poly::lerp_c(cols[usize::from(x > center.x)], hex("#8fd8ff"), 0.6);
        let burst = 1.0 + 1.2 * (1.0 - since / 0.5).max(0.0);
        set_blend(GfxBlend::Add);
        for id in 0..SPARKS {
            let Some(hit) = strike(id, since, 0.3 + 0.05 * (id % 4) as f32, 0.62) else {
                continue;
            };
            let angle = (id as f32 + hash(hit.seed)) / SPARKS as f32 * TAU;
            let (from, to) = (
                ray(angle, 58.0),
                ray(angle + 0.25, 125.0 + 85.0 * hash(hit.seed + 1)),
            );
            let path = jagged(from, to, hit.seed, 0.5);
            bolt(&path, 1.9 * unit, tint(to.x), hit.glow * gain * burst);
            let split = path[JOINTS / 2];
            let fork =
                split + (to - from).rotate(vec2(0.8, if id % 2 == 0 { 0.6 } else { -0.6 })) * 0.42;
            bolt(
                &jagged(split, fork, hit.seed + 7, 0.5),
                1.2 * unit,
                tint(to.x),
                0.7 * hit.glow * gain,
            );
        }
        for id in 0..REACHES {
            let Some(hit) = strike(id + 40, since, 0.8, 0.4) else {
                continue;
            };
            let side = if id % 2 == 0 { -1.0 } else { 1.0 };
            let to = center
                + vec2(
                    side * (260.0 + 200.0 * hash(hit.seed)),
                    (hash(hit.seed + 3) - 0.35) * 240.0,
                ) * unit;
            bolt(
                &jagged(center + vec2(side * 80.0 * unit, 0.0), to, hit.seed, 0.32),
                2.2 * unit,
                tint(to.x),
                hit.glow * gain * burst,
            );
        }
        set_blend(GfxBlend::Alpha);
    }

    pub(super) fn draw_impact_ring(&self, time: f32) {
        let progress = (time - 0.7) / 0.8;
        if (0.0..1.0).contains(&progress) {
            let radius = (90.0 + 380.0 * settle(progress)) * self.ui.s;
            draw_circle_lines(
                self.ui.x(VS_AT.0),
                self.ui.y(VS_AT.1),
                radius,
                4.0 * self.ui.s,
                Color::new(1.0, 0.8, 0.2, 0.7 * (1.0 - progress)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bolt_goes_dark_between_two_strikes() {
        for id in 0..SPARKS {
            let lit = (0..240)
                .filter(|frame| strike(id, *frame as f32 / 60.0, 0.4, 0.5).is_some())
                .count();
            assert!(
                (60..200).contains(&lit),
                "bolt {id} is lit in {lit} of 240 frames"
            );
        }
    }

    #[test]
    fn a_bolt_leaves_and_lands_where_it_was_aimed() {
        let path = jagged(vec2(1.0, 2.0), vec2(90.0, 40.0), 9, 0.5);
        assert_eq!((path[0], path[JOINTS]), (vec2(1.0, 2.0), vec2(90.0, 40.0)));
    }
}
