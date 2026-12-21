use super::Ai;
use crate::input::k;
use crate::matchs::Match;

const WAIT_NEAR: f32 = 480.0;
const WAIT_FAR: f32 = 720.0;
const EDGE_ROOM: f32 = 160.0;

impl Ai {
    pub(super) fn arena_wait(&mut self, m: &Match, me: usize) -> Option<u32> {
        if m.round_state != 2 || !m.arena_waits(me) {
            return None;
        }
        self.arena_live = true;
        self.queue.clear();
        self.hold = 0;
        self.hold_ticks = 0;
        let f = &m.fighters[me];
        let Some(ei) = m.enemy(me, 0) else {
            return Some(0);
        };
        if !f.ctrl || f.state_type == 'A' {
            return Some(0);
        }
        let dx = m.fighters[ei].pos.x - f.pos.x;
        let (toward, away) = if dx > 0.0 { (k::R, k::L) } else { (k::L, k::R) };
        let away_sign = if dx > 0.0 { -1.0 } else { 1.0 };
        let room = m.arena_half - (f.pos.x + away_sign * EDGE_ROOM).abs() > 0.0;
        Some(match dx.abs() {
            d if d < WAIT_NEAR && room => away,
            d if d > WAIT_FAR => toward,
            _ => 0,
        })
    }
}
