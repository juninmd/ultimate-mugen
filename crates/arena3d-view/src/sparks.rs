use crate::cloth::loose_vertex;
use crate::dice::Dice;
use crate::glow::Glow;
use crate::paint::{matte, Tone};
use glam::{Mat3, Quat, Vec3};
use ume_render::scene3d::Surface;

const SPARKS: usize = 260;
const RUBBLE: usize = 90;
const STRETCH: f32 = 0.055;

#[derive(Clone, Copy)]
pub struct Spray {
    pub count: usize,
    pub speed: f32,
    pub aim: Option<f32>,
    pub life: f32,
    pub thick: f32,
    pub lift: f32,
}

pub const SPRAY: Spray = Spray { count: 14, speed: 7.0, aim: None, life: 0.35, thick: 0.035, lift: 2.0 };

struct Bit {
    at: Vec3,
    speed: Vec3,
    life: f32,
    span: f32,
    thick: f32,
    tone: Tone,
}

#[derive(Default)]
pub struct Sparks {
    hot: Vec<Bit>,
    rubble: Vec<Bit>,
}

fn admit(list: &mut Vec<Bit>, limit: usize, bit: Bit) {
    if list.len() >= limit {
        list.remove(0);
    }
    list.push(bit);
}

impl Sparks {
    pub fn spray(&mut self, dice: &mut Dice, at: Vec3, tone: Tone, spray: Spray) {
        for _ in 0..spray.count {
            let angle = match spray.aim {
                Some(aim) => aim + (dice.roll() - 0.5) * 2.0,
                None => dice.turn(),
            };
            let v = spray.speed * (0.35 + dice.roll() * 0.85);
            let up = (dice.roll() - 0.3) * spray.speed * 0.7 + spray.lift;
            let life = spray.life * (0.6 + dice.roll() * 0.7);
            admit(&mut self.hot, SPARKS, Bit { at, speed: Vec3::new(angle.sin() * v, up, angle.cos() * v), life, span: life, thick: spray.thick, tone });
        }
    }

    pub fn chunks(&mut self, dice: &mut Dice, at: Vec3, count: usize, tone: Tone, bulk: f32, tall: f32) {
        for _ in 0..count {
            let (angle, v) = (dice.turn(), 1.5 + dice.roll() * 4.5);
            let life = 1.1 + dice.roll() * 0.7;
            let speed = Vec3::new(angle.sin() * v, 2.0 + dice.roll() * 5.0, angle.cos() * v);
            let thick = (0.08 + dice.roll().powi(2) * 0.3) * bulk;
            admit(&mut self.rubble, RUBBLE, Bit { at: at + Vec3::Y * dice.roll() * tall, speed, life, span: life, thick, tone });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for (list, fall) in [(&mut self.hot, 12.0), (&mut self.rubble, 18.0)] {
            list.retain_mut(|bit| {
                bit.life -= dt;
                bit.speed.y -= fall * dt;
                bit.at += bit.speed * dt;
                bit.life > 0.0
            });
        }
        for bit in &mut self.rubble {
            if bit.at.y < bit.thick * 0.5 {
                bit.at.y = bit.thick * 0.5;
                bit.speed *= Vec3::new(0.7, -0.35, 0.7);
            }
        }
    }

    pub fn shine(&self, glow: &mut Glow) {
        for bit in &self.hot {
            let thick = bit.thick * bit.life / bit.span;
            let speed = bit.speed.length();
            glow.streak(bit.at, bit.speed.normalize_or(Vec3::Y) * (speed * STRETCH).max(thick), thick, bit.tone);
        }
    }

    pub fn pile(&self, out: &mut Surface) {
        for bit in &self.rubble {
            let half = bit.thick * (bit.life / bit.span * 4.0).min(1.0) * 0.5;
            let turn = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Z, bit.speed.normalize_or(Vec3::Z)));
            let color = matte(bit.tone);
            for face in 0..6 {
                let sign = if face % 2 == 0 { 1.0 } else { -1.0 };
                let (n, u, v) = (turn.col(face / 2) * sign, turn.col((face / 2 + 1) % 3) * sign, turn.col((face / 2 + 2) % 3));
                let base = out.vertices.len() as u16;
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    out.vertices.push(loose_vertex(bit.at + (n + u * a + v * b) * half, n, color));
                }
                out.indices.extend([0, 1, 2, 1, 3, 2].map(|k| base + k));
            }
        }
    }
}
