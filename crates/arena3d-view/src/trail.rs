use crate::glow::Glow;
use crate::paint::{encode, linear, shine, Tone};
use glam::Vec3;
use std::collections::VecDeque;

const LENGTH: usize = 40;
const SPAN: f32 = 0.15;
const FILL: usize = 6;

struct Sample {
    base: Vec3,
    tip: Vec3,
    age: f32,
}

#[derive(Default)]
pub struct Trail {
    samples: VecDeque<Sample>,
}

impl Trail {
    pub fn update(&mut self, dt: f32, blade: Option<[Vec3; 2]>) {
        for sample in &mut self.samples {
            sample.age += dt;
        }
        self.samples.retain(|s| s.age < SPAN);
        if let Some([base, tip]) = blade {
            self.extend(dt, base, tip);
        }
        self.samples.truncate(LENGTH);
    }

    fn extend(&mut self, dt: f32, base: Vec3, tip: Vec3) {
        if let Some(last) = self.samples.front().filter(|s| s.age <= dt * 1.5) {
            let (from, before, reach, age) =
                (last.base, last.tip - last.base, tip - base, last.age);
            for i in 1..FILL {
                let k = i as f32 / FILL as f32;
                let point = from.lerp(base, k);
                let ray = before.lerp(reach, k).normalize_or(Vec3::Y) * reach.length();
                self.samples.push_front(Sample {
                    base: point,
                    tip: point + ray,
                    age: age * (1.0 - k),
                });
            }
        }
        self.samples.push_front(Sample {
            base,
            tip,
            age: 0.0,
        });
    }

    pub fn shine(&self, tone: Tone, glow: &mut Glow) {
        let tone = linear(tone);
        let ends = |s: &Sample| {
            let fade = (1.0 - s.age / SPAN).powf(1.6) * 0.75;
            let near = shine(encode(tone.map(|v| v * fade * 0.12)), 1.0);
            let far = shine(encode(tone.map(|v| (v + 0.12).min(1.0) * fade)), 1.0);
            [(s.base, near), (s.tip, far)]
        };
        for (a, b) in self.samples.iter().zip(self.samples.iter().skip(1)) {
            let ([a0, a1], [b0, b1]) = (ends(a), ends(b));
            glow.quad([a0, a1, b0, b1]);
        }
    }
}
