use super::LANE_ALIGN;
use crate::input::k;
use crate::matchs::Match;

const APPROACH: f32 = 120.0;
const AT_ONCE: usize = 2;
const WAITING_GAP: f32 = 22.0;
const WAIT_MIN_X: f32 = 105.0;
const WAIT_MAX_X: f32 = 165.0;
const FLANK_X: f32 = 66.0;

fn toward(gap: f32) -> u32 {
    if gap > 0.0 {
        k::LANE_DOWN
    } else {
        k::LANE_UP
    }
}

fn toward_x(dx: f32) -> u32 {
    if dx > 6.0 {
        k::R
    } else if dx < -6.0 {
        k::L
    } else {
        0
    }
}

fn slot_in_crowd(m: &Match, me: usize, target: usize) -> (usize, Option<usize>) {
    let near = |i: usize| (m.fighters[i].pos.x - m.fighters[target].pos.x).abs();
    let distance = near(me);
    let side = m.fighters[me].side;
    let mut ahead = 0usize;
    let mut lead: Option<(f32, usize)> = None;
    for i in 0..m.fighters.len() {
        let f = &m.fighters[i];
        if i == me || f.is_helper || !f.alive || f.destroyed || f.side != side {
            continue;
        }
        let d = near(i);
        if (d, i) < (distance, me) {
            ahead += 1;
            if lead.is_none_or(|(best, bi)| (d, i) < (best, bi)) {
                lead = Some((d, i));
            }
        }
    }
    (ahead, lead.map(|(_, i)| i))
}

pub fn ai_lane_bits(m: &Match, me: usize) -> u32 {
    if !m.lanes.active {
        return 0;
    }
    let Some(target) = m.enemy(me, 0) else {
        return 0;
    };
    let distance = (m.fighters[me].pos.x - m.fighters[target].pos.x).abs();
    let gap = m.lane_of(target) - m.lane_of(me);
    let (ahead, _) = slot_in_crowd(m, me, target);
    if ahead >= AT_ONCE {
        let away = if gap == 0.0 { 1.0 } else { -gap };
        return if gap.abs() < WAITING_GAP {
            toward(away)
        } else {
            0
        };
    }
    if gap.abs() <= LANE_ALIGN || ahead > 0 && distance > APPROACH {
        0
    } else {
        toward(gap)
    }
}

pub fn ai_brawler_step(m: &Match, me: usize) -> Option<u32> {
    if !m.lanes.active || m.round_state != 2 {
        return None;
    }
    let f = &m.fighters[me];
    if f.side != 1 || f.def.boss || !f.ctrl || f.move_type == 'H' {
        return None;
    }
    let target = m.enemy(me, 0)?;
    let tx = m.fighters[target].pos.x;
    let dx = tx - f.pos.x;
    let dist = dx.abs();
    let lane_bits = ai_lane_bits(m, me);
    let (ahead, lead) = slot_in_crowd(m, me, target);
    if ahead >= AT_ONCE {
        let horiz = if dist < WAIT_MIN_X {
            toward_x(-dx)
        } else if dist > WAIT_MAX_X {
            toward_x(dx)
        } else {
            0
        };
        return Some(horiz | lane_bits);
    }
    if ahead == 1 {
        if let Some(first) = lead {
            let lead_right = m.fighters[first].pos.x >= tx;
            let me_right = f.pos.x >= tx;
            if lead_right == me_right && dist > 38.0 {
                let flank_x = tx + if lead_right { -FLANK_X } else { FLANK_X };
                return Some(toward_x(flank_x - f.pos.x) | lane_bits);
            }
        }
    }
    if !m.same_lane(me, target) {
        return Some(toward_x(dx) | lane_bits);
    }
    None
}
