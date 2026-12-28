use super::Ai;
use crate::fighter::Fighter;
use crate::input::k;
use crate::matchs::{Match, Peril, PerilKind, Storm, BOLT_HALF};

const JUMP_AT: f32 = 100.0;
const DUCK_AT: f32 = 90.0;
const WAVE_GONE: f32 = -34.0;
const BOLT_ROOM: f32 = 30.0;
const ARM: f32 = 18.0;
const GUARD_AT: f32 = 140.0;
const GUARD_SHARE: f32 = 0.7;
const BLOWS: [u32; 4] = [k::X, k::Y, k::A, k::B];
const WAVE_NEARS: f32 = 300.0;
const WAVE_SOON: i32 = 14;
const BLOW_REST: i32 = 14;

impl Ai {
    pub(super) fn storm_stance(&mut self, m: &Match, me: usize) -> Option<u32> {
        let storm = m.storm.as_ref().filter(|_| m.round_state == 2)?;
        let f = &m.fighters[me];
        if storm.id == f.id {
            return self.commands_the_storm(storm);
        }
        dodge(storm, f).or_else(|| self.brawls(m, me, storm.id))
    }

    fn commands_the_storm(&mut self, storm: &Storm) -> Option<u32> {
        storm.rages().then(|| {
            self.queue.clear();
            self.hold_ticks = 0;
            0
        })
    }

    fn brawls(&mut self, m: &Match, me: usize, villain: u32) -> Option<u32> {
        let f = &m.fighters[me];
        let e = &m.fighters[m.idx(villain)?];
        if !f.ctrl || f.state_type == 'A' || f.faction == e.faction {
            return None;
        }
        self.queue.clear();
        self.cooldown = (self.cooldown - 1).max(0);
        let gap = e.pos.x - f.pos.x;
        let (toward, away) = if gap > 0.0 { (k::R, k::L) } else { (k::L, k::R) };
        if e.move_type == 'A' && gap.abs() < GUARD_AT && self.r() < GUARD_SHARE {
            return Some(away);
        }
        if gap.abs() > ARM + f.front_width() + e.front_width() {
            return Some(toward);
        }
        if self.cooldown > 0 || storm_nears(m, f) {
            return Some(0);
        }
        self.cooldown = BLOW_REST;
        let pick = (self.r() * BLOWS.len() as f32) as usize % BLOWS.len();
        Some(BLOWS[pick])
    }
}

fn storm_nears(m: &Match, f: &Fighter) -> bool {
    let near = |peril: &Peril| (0.0..WAVE_NEARS).contains(&peril.ahead_of(f.pos.x));
    m.storm.as_ref().is_some_and(|storm| {
        storm
            .live_perils()
            .any(|peril| peril.kind != PerilKind::Bolt && peril.warn < WAVE_SOON && near(peril))
    })
}

fn dodge(storm: &Storm, f: &Fighter) -> Option<u32> {
    if f.state_type == 'A' || !(f.ctrl || f.state_type == 'C') {
        return None;
    }
    storm.live_perils().find_map(|peril| {
        let gap = peril.ahead_of(f.pos.x);
        match peril.kind {
            PerilKind::Ray if peril.loose() && (0.0..JUMP_AT).contains(&gap) => Some(k::U),
            PerilKind::Blade if peril.loose() && (WAVE_GONE..DUCK_AT).contains(&gap) => Some(k::D),
            PerilKind::Bolt if peril.age == 0 && gap.abs() < BOLT_HALF + BOLT_ROOM => {
                Some(if gap < 0.0 { k::L } else { k::R })
            }
            _ => None,
        }
    })
}
