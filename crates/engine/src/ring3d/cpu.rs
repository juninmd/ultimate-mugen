use crate::input::k;
use crate::matchs::Match;

const PLAN_TICKS: i64 = 48;
const DODGE_RANGE: f32 = 130.0;

fn dice(m: &Match, me: usize, turn: i64) -> u32 {
    let mut x = (turn as u32).wrapping_mul(0x9e37_79b9)
        ^ m.fighters[me].id.wrapping_mul(0x85eb_ca6b)
        ^ (m.round_no as u32) << 9;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^ (x >> 12)
}

pub(crate) fn ring_bits(m: &Match, me: usize, level: i32) -> u32 {
    if m.ring3d.is_none() || m.round_state != 2 || !m.fighters[me].free_feet() {
        return 0;
    }
    let roll = dice(m, me, m.game_time / PLAN_TICKS) % 100;
    let side = if roll % 2 == 0 {
        k::LANE_UP
    } else {
        k::LANE_DOWN
    };
    let f = &m.fighters[me];
    let shot_near = m
        .projectiles
        .iter()
        .any(|p| p.faction != f.faction && !p.dying && (p.pos.x - f.pos.x).abs() < DODGE_RANGE);
    if shot_near && (roll as i32) < level * 9 {
        return side | k::DODGE;
    }
    let close = m
        .enemy(me, 0)
        .is_some_and(|e| (m.fighters[e].pos.x - f.pos.x).abs() < DODGE_RANGE);
    if roll < if close { 16 } else { 34 } {
        side
    } else {
        0
    }
}
