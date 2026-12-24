use crate::dice::Dice;
use crate::glow::Glow;
use crate::paint::{shine, Tone};
use glam::Vec3;
use std::f32::consts::TAU;

const RINGS: usize = 14;
const STARS: usize = 10;
const TURNS: usize = 40;
const HOLE: f32 = 0.78;
const DARK: [u8; 4] = [0; 4];

#[derive(Clone, Copy)]
pub enum Lie {
    Flat,
    Upright(f32),
}

struct Ring {
    at: Vec3,
    tone: Tone,
    scale: f32,
    lie: Lie,
    life: f32,
    span: f32,
}

struct Star {
    at: Vec3,
    tone: Tone,
    scale: f32,
    spin: f32,
    life: f32,
}

const STAR_SPAN: f32 = 0.16;

#[derive(Default)]
pub struct Bursts {
    rings: Vec<Ring>,
    stars: Vec<Star>,
}

impl Bursts {
    pub fn ring(&mut self, at: Vec3, tone: Tone, scale: f32, span: f32, lie: Lie) {
        if self.rings.len() >= RINGS {
            self.rings.remove(0);
        }
        self.rings.push(Ring { at, tone, scale, lie, life: span, span });
    }

    pub fn star(&mut self, dice: &mut Dice, at: Vec3, tone: Tone, scale: f32) {
        if self.stars.len() >= STARS {
            self.stars.remove(0);
        }
        self.stars.push(Star { at, tone, scale, spin: dice.turn(), life: STAR_SPAN });
    }

    pub fn update(&mut self, dt: f32) {
        self.rings.retain_mut(|r| {
            r.life -= dt;
            r.life > 0.0
        });
        self.stars.retain_mut(|s| {
            s.life -= dt;
            s.life > 0.0
        });
    }

    pub fn shine(&self, glow: &mut Glow) {
        for ring in &self.rings {
            let k = ring.life / ring.span;
            let radius = ring.scale * (0.25 + 0.75 * (1.0 - k * k));
            let (u, v) = match ring.lie {
                Lie::Flat => (Vec3::X, Vec3::Z),
                Lie::Upright(angle) => (Vec3::new(angle.cos(), 0.0, -angle.sin()), Vec3::Y),
            };
            let color = shine(ring.tone, k * 0.4);
            let spoke = |n: usize| {
                let (s, c) = (n as f32 / TURNS as f32 * TAU).sin_cos();
                (u * c + v * s) * radius
            };
            for n in 0..TURNS {
                let (a, b) = (spoke(n), spoke(n + 1));
                glow.quad([(ring.at + a * HOLE, color), (ring.at + a, color), (ring.at + b * HOLE, color), (ring.at + b, color)]);
            }
        }
        for star in &self.stars {
            star.shine(glow);
        }
    }
}

impl Star {
    fn shine(&self, glow: &mut Glow) {
        let k = self.life / STAR_SPAN;
        let half = self.scale * (0.6 + 0.6 * (1.0 - k)) * 0.5;
        let at = self.at + (glow.eye - self.at).normalize_or(Vec3::Z) * 0.6;
        let (right, up) = glow.facing(at);
        let ray = |angle: f32, reach: f32| {
            let (s, c) = angle.sin_cos();
            at + (right * c + up * s) * half * reach
        };
        let power = k * 0.75;
        let (core, haze) = (shine(self.tone, power), shine(self.tone, power * 0.4));
        for n in 0..16 {
            let (a, b) = (n as f32 / 16.0 * TAU, (n + 1) as f32 / 16.0 * TAU);
            for (place, color) in [(at, core), (ray(a, 0.22), haze), (ray(b, 0.22), haze)] {
                glow.corner(place, color);
            }
            glow.quad([(ray(a, 0.22), haze), (ray(b, 0.22), haze), (ray(a, 0.7), DARK), (ray(b, 0.7), DARK)]);
        }
        for n in 0..9 {
            let angle = self.spin + n as f32 / 9.0 * TAU + (n % 2) as f32 * 0.2;
            let reach = if n % 3 == 0 { 0.97 } else { 0.56 + (n % 2) as f32 * 0.19 };
            for (place, color) in [(ray(angle - 1.57, 0.07), core), (ray(angle + 1.57, 0.07), core), (ray(angle, reach), core)] {
                glow.corner(place, color);
            }
        }
    }
}
