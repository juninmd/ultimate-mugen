use super::Ai;
use crate::fighter::Fighter;
use crate::input::k;
use crate::matchs::{Gun, Match, Ordeal, Peril, PerilKind, Rite};

mod bloom;
mod caldera;
mod court;
mod deck;
mod mirage;
mod moonless;
mod throne;
mod toll;
mod whiteout;

const JUMP_AT: f32 = 100.0;
const DUCK_AT: f32 = 90.0;
const WAVE_GONE: f32 = -34.0;
const BOLT_ROOM: f32 = 30.0;
const SWEEP_FEAR: f32 = 150.0;
const ARM: f32 = 18.0;
const GUARD_AT: f32 = 140.0;
const GUARD_SHARE: f32 = 0.7;
const BLOWS: [u32; 4] = [k::X, k::Y, k::A, k::B];
const WAVE_NEARS: f32 = 300.0;
const WAVE_SOON: i32 = 14;
const BLOW_REST: i32 = 14;

impl Ai {
    pub(super) fn ordeal_stance(&mut self, m: &Match, me: usize) -> Option<u32> {
        let ordeal = m.ordeal.as_ref().filter(|_| m.round_state == 2)?;
        let f = &m.fighters[me];
        if ordeal.id == f.id {
            return match ordeal.rite {
                Rite::Caldera => self.charges(m, me, ordeal),
                _ => self.commands_the_ordeal(ordeal),
            };
        }
        if ordeal.court.fields(f.id) {
            return self.waits_for_an_order(m, me, ordeal);
        }
        match ordeal.rite {
            Rite::Court => self.thins_the_horde(m, me, ordeal),
            Rite::Caldera if ordeal.crack == 0 => self.baits(m, me, ordeal),
            Rite::Deck if ordeal.crack == 0 => self.mans_the_guns(m, me, ordeal),
            Rite::Throne if ordeal.crack == 0 => self.breaks_the_pillars(m, me, ordeal),
            Rite::Whiteout if ordeal.crack == 0 => self.carries_the_fire(m, me, ordeal),
            Rite::Moonless if ordeal.crack == 0 => self.turns_the_mirrors(m, me, ordeal),
            Rite::Mirage if ordeal.crack == 0 => self.seeks_the_true_one(m, me, ordeal),
            Rite::Toll if ordeal.crack == 0 => self.answers_the_bell(m, me, ordeal),
            Rite::Bloom if ordeal.crack == 0 => self.follows_the_eye(m, me, ordeal),
            _ => dodge(ordeal, f, |_| true).or_else(|| self.brawls(m, me, ordeal.id)),
        }
    }

    fn commands_the_ordeal(&mut self, ordeal: &Ordeal) -> Option<u32> {
        (ordeal.rages() || ordeal.toll.duel.is_some()).then(|| {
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
        let (toward, away) = if gap > 0.0 {
            (k::R, k::L)
        } else {
            (k::L, k::R)
        };
        if e.move_type == 'A' && gap.abs() < GUARD_AT && self.r() < GUARD_SHARE {
            return Some(away);
        }
        if gap.abs() > ARM + f.front_width() + e.front_width() {
            return Some(toward);
        }
        if self.cooldown > 0 || waves_near(m, f) {
            return Some(0);
        }
        self.cooldown = BLOW_REST;
        let pick = (self.r() * BLOWS.len() as f32) as usize % BLOWS.len();
        Some(BLOWS[pick])
    }
}

fn waves_near(m: &Match, f: &Fighter) -> bool {
    let near = |peril: &Peril| (0.0..WAVE_NEARS).contains(&peril.ahead_of(f.pos.x));
    m.ordeal.as_ref().is_some_and(|ordeal| {
        ordeal
            .live_perils()
            .any(|peril| peril.kind != PerilKind::Bolt && peril.warn < WAVE_SOON && near(peril))
    })
}

fn leaps_or_ducks(ordeal: &Ordeal, f: &Fighter) -> Option<u32> {
    dodge(ordeal, f, |peril| peril.kind != PerilKind::Bolt)
}

fn dodge(ordeal: &Ordeal, f: &Fighter, feared: fn(&Peril) -> bool) -> Option<u32> {
    if f.state_type == 'A' || !(f.ctrl || f.state_type == 'C') {
        return None;
    }
    ordeal
        .live_perils()
        .filter(|peril| feared(peril))
        .find_map(|peril| {
            let gap = peril.ahead_of(f.pos.x);
            match peril.kind {
                PerilKind::Ray if peril.loose() && (0.0..JUMP_AT).contains(&gap) => Some(k::U),
                PerilKind::Blade if peril.loose() && (WAVE_GONE..DUCK_AT).contains(&gap) => {
                    Some(k::D)
                }
                PerilKind::Bolt if peril.nature.sweep > 0.0 => {
                    let caught = -peril.nature.half - BOLT_ROOM..SWEEP_FEAR;
                    caught.contains(&gap).then(|| {
                        let side = if gap < 0.0 { -peril.dir } else { peril.dir };
                        if side < 0.0 {
                            k::L
                        } else {
                            k::R
                        }
                    })
                }
                PerilKind::Bolt if peril.age == 0 && gap.abs() < peril.nature.half + BOLT_ROOM => {
                    Some(if gap < 0.0 { k::L } else { k::R })
                }
                _ => None,
            }
        })
}
