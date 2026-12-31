use super::quality;
use super::Vfx;
use crate::gfx::*;
use std::f32::consts::{PI, TAU};
use ume_engine::matchs::Match;

const GOLD: [f32; 3] = [1.0, 0.84, 0.25];
const STARS: usize = 4;
const TURN_TICKS: f32 = 90.0;
const ORBIT: Vec2 = Vec2::new(24.0, 6.0);
const STAR_SIZE: f32 = 6.5;
const HEAD_GAP: f32 = 8.0;

impl Vfx {
    pub(super) fn on_boss_stun(&mut self, fighter: u32, m: &Match) {
        let Some(f) = m.fighters.iter().find(|f| f.id == fighter) else {
            return;
        };
        let (x, y, _) = Self::chest_of(f);
        self.ring(x, y, 120.0, 0.6, 2.6, GOLD);
        self.glow(x, y, 50.0, 0.35, GOLD);
        self.light(x, y, 160.0, 0.6, GOLD);
        self.spark_burst(x, y, 1.0, quality::count(22), 8.0, GOLD, PI);
        self.sfx.push("guardbreak");
    }
}

fn orbit(star: usize, stun: u32) -> (Vec2, f32) {
    let turn = stun as f32 / TURN_TICKS + star as f32 / STARS as f32;
    let (sin, cos) = (turn * TAU).sin_cos();
    (vec2(cos, sin) * ORBIT, 0.8 + 0.2 * sin)
}

fn star(center: Vec2, radius: f32, color: Color) {
    let rim = |k: usize| {
        let angle = k as f32 * PI / 5.0 - PI / 2.0;
        let reach = if k % 2 == 0 { radius } else { radius * 0.45 };
        center + vec2(angle.cos(), angle.sin()) * reach
    };
    for k in 0..10 {
        draw_triangle(center, rim(k), rim(k + 1), color);
    }
}

pub(super) fn draw_stars(tp: &impl Fn(f32, f32) -> Vec2, scale: f32, m: &Match) {
    let Some(rules) = m.boss.filter(|rules| rules.stunned()) else {
        return;
    };
    let Some(f) = m.fighters.iter().find(|f| f.id == rules.id) else {
        return;
    };
    let clock = if crate::tweaks::current().reduce_motion {
        0
    } else {
        rules.stun
    };
    let head = f.pos.y + f.lane - crate::cinematic::standing_height(f) - HEAD_GAP;
    for k in 0..STARS {
        let (offset, depth) = orbit(k, clock);
        let at = tp(f.pos.x + offset.x, head + offset.y);
        let radius = STAR_SIZE * depth * scale;
        star(at, radius * 1.35, Color::new(0.25, 0.12, 0.0, 0.9 * depth));
        star(at, radius, Color::new(GOLD[0], GOLD[1], GOLD[2], depth));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stars_spread_around_the_head_and_come_back_after_a_turn() {
        for k in 0..STARS {
            let (at, depth) = orbit(k, 30);
            assert!(at.x.abs() <= ORBIT.x && at.y.abs() <= ORBIT.y);
            assert!((0.6..=1.0).contains(&depth));
            let (again, _) = orbit(k, 30 + TURN_TICKS as u32);
            assert!((again - at).length() < 1e-3);
            let (next, _) = orbit((k + 1) % STARS, 30);
            assert!((next - at).length() > 5.0, "stars do not overlap");
        }
    }
}
