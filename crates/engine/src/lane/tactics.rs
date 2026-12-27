use super::LANE_ALIGN;
use crate::input::k;
use crate::matchs::Match;

const APPROACH: f32 = 120.0;
const AT_ONCE: usize = 2;
const WAITING_GAP: f32 = 20.0;

fn toward(gap: f32) -> u32 {
    if gap > 0.0 { k::LANE_DOWN } else { k::LANE_UP }
}

pub fn ai_lane_bits(m: &Match, me: usize) -> u32 {
    if !m.lanes.active {
        return 0;
    }
    let Some(target) = m.enemy(me, 0) else { return 0 };
    let near = |i: usize| (m.fighters[i].pos.x - m.fighters[target].pos.x).abs();
    let distance = near(me);
    let gap = m.lane_of(target) - m.lane_of(me);
    let side = m.fighters[me].side;
    let ahead = (0..m.fighters.len())
        .filter(|&i| i != me && !m.fighters[i].is_helper && m.fighters[i].alive && m.fighters[i].side == side)
        .filter(|&i| (near(i), i) < (distance, me))
        .count();
    if ahead >= AT_ONCE {
        let away = if gap == 0.0 { 1.0 } else { -gap };
        return if gap.abs() < WAITING_GAP { toward(away) } else { 0 };
    }
    if gap.abs() <= LANE_ALIGN || ahead > 0 && distance > APPROACH {
        0
    } else {
        toward(gap)
    }
}
