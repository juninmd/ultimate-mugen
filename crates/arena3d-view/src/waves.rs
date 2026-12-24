use crate::glow::Glow;
use crate::paint::{self, Tone};
use glam::{Mat4, Vec3};
use std::f32::consts::FRAC_PI_2;
use ume_arena3d::{Shot, ShotKind};

const ARC: usize = 24;
const WHITE: Tone = [1.0; 3];

fn crescent(glow: &mut Glow, turn: &Mat4, radius: f32, thick: f32, color: [u8; 4]) {
    let edge = |n: usize| {
        let k = n as f32 / ARC as f32 * 2.0 - 1.0;
        let (outer, inner) = ((k * 1.25).sin_cos(), (k * 1.05).sin_cos());
        let out = Vec3::new(outer.1 * radius - radius, outer.0 * radius, 0.0);
        let inn = Vec3::new(inner.1 * radius * 0.98 - thick - radius, inner.0 * radius * 0.98, 0.0);
        let (out, inn) = if n == 0 || n == ARC { (out, out) } else { (out, inn) };
        [(turn.transform_point3(out), color), (turn.transform_point3(inn), color)]
    };
    for n in 0..ARC {
        let ([a0, a1], [b0, b1]) = (edge(n), edge(n + 1));
        glow.quad([a0, a1, b0, b1]);
    }
}

pub fn center(shot: &Shot) -> Vec3 {
    Vec3::from(shot.at) + Vec3::Y * if shot.kind == ShotKind::Special { 1.7 } else { 1.05 }
}

pub fn shine(shot: &Shot, tone: Tone, glow: &mut Glow) {
    let place = Mat4::from_translation(center(shot)) * Mat4::from_rotation_y(shot.angle);
    let upright = Mat4::from_rotation_y(-FRAC_PI_2);
    if shot.kind == ShotKind::Special {
        let lying = Mat4::from_translation(Vec3::Y * -0.4) * Mat4::from_rotation_x(-FRAC_PI_2) * Mat4::from_rotation_z(-FRAC_PI_2);
        for (radius, thick, tone, power) in [(2.5, 1.15, tone, 0.9), (2.2, 0.55, WHITE, 0.95), (2.9, 0.8, tone, 0.35)] {
            let color = paint::shine(tone, power);
            crescent(glow, &(place * upright), radius, thick, color);
            crescent(glow, &(place * lying), radius, thick, color);
        }
        return;
    }
    let tilt = Mat4::from_rotation_z(0.5);
    for (radius, thick, tone, power) in [(1.0, 0.42, tone, 0.9), (0.92, 0.2, WHITE, 0.95)] {
        crescent(glow, &(place * tilt * upright), radius, thick, paint::shine(tone, power));
    }
}
