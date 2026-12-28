use super::*;

mod globe;
mod perils;
mod volley;

pub use globe::{Globe, GLOBE_REACH, GLOBE_TICKS};
pub use perils::{Peril, PerilKind, BLADE_ROOF, BOLT_HALF, RAY_HEIGHT};
pub use volley::{MAX_PERILS, ROD_STEP};

pub const STORM_HITS: u8 = 5;
pub const STORM_HALF_WIDTH: f32 = super::ARENA_HALF_WIDTH * super::ARENA_MAP_SCALE as f32;
const HIT_SHARE: f32 = 0.04;
const EDGE_ROOM: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StormEvent {
    Immune {
        fighter: u32,
        x: f32,
        y: f32,
    },
    Globe {
        fighter: u32,
        x: f32,
    },
    Warned {
        kind: PerilKind,
        x: f32,
    },
    Loosed {
        kind: PerilKind,
        x: f32,
    },
    Struck {
        kind: PerilKind,
        fighter: u32,
        x: f32,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Storm {
    pub id: u32,
    pub taken: u8,
    pub globe: Option<Globe>,
    pub perils: [Option<Peril>; MAX_PERILS],
    recoil: i32,
    unpaid: u8,
    life: f32,
    rest: i32,
    volleys: u32,
}

impl Storm {
    fn new(id: u32, life: f32) -> Self {
        Storm {
            id,
            taken: 0,
            globe: None,
            perils: Default::default(),
            recoil: 0,
            unpaid: 0,
            life,
            rest: volley::FIRST_REST,
            volleys: 0,
        }
    }

    pub fn rages(&self) -> bool {
        self.perils.iter().any(Option::is_some)
    }

    pub fn live_perils(&self) -> impl Iterator<Item = &Peril> {
        self.perils
            .iter()
            .flatten()
            .filter(|peril| peril.delay == 0)
    }
}

pub fn is_physical(hd: &HitDefData) -> bool {
    hd.attr_kind
        .iter()
        .any(|kind| matches!(kind.as_str(), "NA" | "NT"))
}

impl Match {
    pub fn enable_storm(&mut self) -> bool {
        let Some(villain) = self
            .fighters
            .iter()
            .position(|f| !f.is_helper && f.side == 1)
        else {
            return false;
        };
        self.arena_half = STORM_HALF_WIDTH;
        self.enable_power_arena();
        self.elixir = None;
        self.grudge = None;
        self.storm = Some(Storm::new(
            self.fighters[villain].id,
            self.fighters[villain].life,
        ));
        true
    }

    pub(super) fn calm_storm(&mut self) {
        let Some(id) = self.storm.as_ref().map(|storm| storm.id) else {
            return;
        };
        let life = self.idx(id).map_or(0.0, |i| self.fighters[i].life);
        self.storm = Some(Storm::new(id, life));
    }

    pub(super) fn storm_refuses(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
        guarded: bool,
    ) -> bool {
        let id = self.fighters[d].id;
        let Some(storm) = self.storm.as_mut().filter(|storm| storm.id == id) else {
            return false;
        };
        let physical = proj.is_none() && is_physical(hd);
        if physical && storm.taken < STORM_HITS {
            if !guarded {
                storm.taken += 1;
                storm.unpaid += 1;
                storm.recoil = if storm.taken == STORM_HITS {
                    globe::RECOIL_TICKS
                } else {
                    0
                };
            }
            return false;
        }
        let now = self.game_time;
        let f = &mut self.fighters[a];
        if let Some((pid, _)) = proj {
            f.proj_contacts.push(('g', pid, now));
        } else {
            f.move_contact = 1;
            f.move_guarded = 1;
            f.hit_pause = hd.guard_pause_p1;
        }
        if !physical {
            self.events.push(Event::Storm(StormEvent::Immune {
                fighter: id,
                x: at.0,
                y: at.1,
            }));
        }
        true
    }

    pub(super) fn storm_step(&mut self) {
        let Some(mut storm) = self.storm.take() else {
            return;
        };
        self.hold_fighters_on_storm_map();
        if let Some(i) = self.idx(storm.id) {
            self.settle_storm_life(&mut storm, i);
            if self.pause.is_none() {
                self.step_globe(&mut storm, i);
                self.step_perils(&mut storm, i);
            }
        }
        self.storm = Some(storm);
    }

    fn settle_storm_life(&mut self, storm: &mut Storm, i: usize) {
        let f = &mut self.fighters[i];
        let unpaid = std::mem::take(&mut storm.unpaid);
        if !f.alive || f.life <= 0.0 {
            storm.life = f.life;
            return;
        }
        let hurt = unpaid > 0 || f.move_type == 'H' || f.state_giver.is_some();
        if hurt {
            let owed = storm.life - f32::from(unpaid) * HIT_SHARE * f.life_max;
            f.life = f.life.min(owed.max(1.0));
        } else {
            f.life = storm.life;
        }
        storm.life = f.life;
    }

    fn hold_fighters_on_storm_map(&mut self) {
        let edge = self.arena_half - EDGE_ROOM;
        for f in self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.pos.x.abs() > edge)
        {
            f.pos.x = f.pos.x.clamp(-edge, edge);
            f.pos.y = f.pos.y.min(0.0);
        }
    }
}
