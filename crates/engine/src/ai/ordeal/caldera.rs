use super::*;

const CHARGE_GAP: f32 = 34.0;
const LURE_ROOM: f32 = 26.0;
const LURE_SLACK: f32 = 14.0;
const EDGE_FEAR: f32 = 220.0;
const LEAP_GAP: f32 = 110.0;

fn waves(ordeal: &Ordeal) -> bool {
    ordeal
        .live_perils()
        .any(|peril| peril.kind != PerilKind::Bolt)
}

impl Ai {
    pub(super) fn charges(&mut self, m: &Match, me: usize, ordeal: &Ordeal) -> Option<u32> {
        if ordeal.crack > 0 {
            return None;
        }
        let f = &m.fighters[me];
        let e = &m.fighters[m.enemy(me, 0)?];
        let gap = e.pos.x - f.pos.x;
        let near = CHARGE_GAP + f.front_width() + e.front_width();
        if !f.ctrl || f.state_type == 'A' {
            return None;
        }
        if gap.abs() <= near {
            return waves(ordeal).then_some(0);
        }
        self.queue.clear();
        Some(if gap > 0.0 { k::R } else { k::L })
    }

    pub(super) fn baits(&mut self, m: &Match, me: usize, ordeal: &Ordeal) -> Option<u32> {
        let f = &m.fighters[me];
        let e = &m.fighters[m.idx(ordeal.id)?];
        if !f.ctrl || f.state_type == 'A' || f.faction == e.faction {
            return None;
        }
        self.queue.clear();
        if let Some(step) = leaps_or_ducks(ordeal, f) {
            return Some(step);
        }
        let gap = e.pos.x - f.pos.x;
        let (toward, away) = if gap > 0.0 {
            (k::R, k::L)
        } else {
            (k::L, k::R)
        };
        let cornered = f.pos.x.abs() > m.arena_half - EDGE_FEAR && f.pos.x * gap < 0.0;
        if cornered && gap.abs() < LEAP_GAP {
            return Some(toward | k::U);
        }
        let guard = if e.move_type == 'A' { away } else { 0 };
        let Some(vent) = ordeal
            .live_perils()
            .find(|peril| peril.kind == PerilKind::Bolt && peril.age <= peril.nature.bite)
        else {
            return Some(guard);
        };
        let post = vent.x - gap.signum() * (vent.nature.half + LURE_ROOM);
        let off = post - f.pos.x;
        if off.abs() <= LURE_SLACK {
            return Some(guard);
        }
        Some(if off > 0.0 { k::R } else { k::L })
    }
}
