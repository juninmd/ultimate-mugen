use super::*;

mod battery;
mod bloom;
mod court;
mod crack;
mod events;
mod globe;
mod hearth;
mod mirage;
mod moon;
mod perils;
mod rite;
mod shrine;
mod toll;
mod volley;

pub use battery::{Battery, Gun, Shot, FUSE_TICKS, GUN_STEP, RELOAD_TICKS, SHOT_HIGH};
pub use bloom::{Bloom, Eye, Tree, EYE_HALF, FLAYED, MAX_TREES, TREE_REST, TREE_STEP, VEIL};
pub use court::{
    Chandelier, Court, CHANDELIER_FALL, CHANDELIER_REST, CHANDELIER_STEP, MAX_CHANDELIERS,
    MAX_GUARDS, ORDER_TICKS,
};
pub use crack::CRACK_TICKS;
pub use events::OrdealEvent;
pub use globe::{Globe, GLOBE_REACH, GLOBE_TICKS};
pub use hearth::{
    Fire, Hearth, FIRE_STEP, FROZEN_TICKS, HEAT_FULL, KINDLED, MANTLE, NUMB, SNUFFED_TICKS,
};
pub use mirage::{Lamp, Mirage, CLARITY_TICKS, IMAGE_STEP, LAMP_REST, LAMP_STEP, MAX_IMAGES};
pub use moon::{
    Beam, Glint, Mirror, Moon, BEAM_HALF, DULL_TICKS, MAX_BEAMS, MIRROR_STEP, MOON_HITS,
};
pub use perils::{Peril, PerilKind, BLADE_ROOF, RAY_HEIGHT};
pub use rite::{Nature, Rite};
pub use shrine::{Pillar, Shrine, PILLAR_HEALTH, PILLAR_SHAKE, PILLAR_STEP};
pub use toll::{Bell, Duel, Toll, BELL_REST, BELL_STEP, PARRY_TICKS, TOLL_REST, WAKE_TICKS};
pub use volley::{MAX_PERILS, ROD_STEP, VENT_STEP};

pub const STORM_HITS: u8 = 5;
pub const ORDEAL_HALF: f32 = super::ARENA_HALF_WIDTH * super::ARENA_MAP_SCALE as f32;
const EDGE_ROOM: f32 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Ordeal {
    pub id: u32,
    pub rite: Rite,
    pub taken: u8,
    pub crack: i32,
    pub globe: Option<Globe>,
    pub perils: [Option<Peril>; MAX_PERILS],
    pub battery: Battery,
    pub shrine: Shrine,
    pub hearth: Hearth,
    pub moon: Moon,
    pub mirage: Mirage,
    pub toll: Toll,
    pub bloom: Bloom,
    pub court: Court,
    recoil: i32,
    unpaid: u8,
    life: f32,
    floor: f32,
    rest: i32,
    volleys: u32,
}

impl Ordeal {
    fn new(rite: Rite, id: u32, life: f32) -> Self {
        Ordeal {
            id,
            rite,
            taken: 0,
            crack: 0,
            globe: None,
            perils: Default::default(),
            battery: Battery::of(rite),
            shrine: Shrine::of(rite),
            hearth: Hearth::of(rite),
            moon: Moon::of(rite),
            mirage: Mirage::of(rite),
            toll: Toll::of(rite),
            bloom: Bloom::of(rite),
            court: Court::default(),
            recoil: 0,
            unpaid: 0,
            life,
            floor: 0.0,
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
    pub fn enable_ordeal(&mut self, rite: Rite) -> bool {
        let Some(villain) = self
            .fighters
            .iter()
            .position(|f| !f.is_helper && f.side == 1)
        else {
            return false;
        };
        if rite == Rite::Court && self.guards_of(villain).next().is_none() {
            return false;
        }
        self.arena_half = rite.half();
        self.enable_power_arena();
        self.elixir = None;
        self.grudge = None;
        self.ordeal = Some(Ordeal::new(
            rite,
            self.fighters[villain].id,
            self.fighters[villain].life,
        ));
        self.muster_court();
        true
    }

    pub(super) fn calm_ordeal(&mut self) {
        let Some((rite, id)) = self.ordeal.as_ref().map(|ordeal| (ordeal.rite, ordeal.id)) else {
            return;
        };
        let life = self.idx(id).map_or(0.0, |i| self.fighters[i].life);
        self.ordeal = Some(Ordeal::new(rite, id, life));
        self.muster_court();
    }

    pub(super) fn ordeal_refuses(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
        guarded: bool,
    ) -> bool {
        let id = self.fighters[d].id;
        let Some(ordeal) = self.ordeal.as_mut().filter(|ordeal| ordeal.id == id) else {
            return false;
        };
        let felt = ordeal.feels(proj.is_none() && is_physical(hd));
        if felt && ordeal.recoil == 0 {
            if !guarded {
                ordeal.count_blow();
            }
            return false;
        }
        let earned = !felt
            && proj.is_none()
            && (self.burn_mantle(a, d) || self.unmask(a, d) || self.strip_petals(a, d));
        let now = self.game_time;
        let f = &mut self.fighters[a];
        if let Some((pid, _)) = proj {
            f.proj_contacts.push(('g', pid, now));
        } else {
            f.move_contact = 1;
            f.move_guarded = 1;
            f.hit_pause = hd.guard_pause_p1;
        }
        if !felt && !earned {
            self.events.push(Event::Ordeal(OrdealEvent::Immune {
                fighter: id,
                x: at.0,
                y: at.1,
            }));
        }
        true
    }

    pub(super) fn ordeal_step(&mut self) {
        let Some(mut ordeal) = self.ordeal.take() else {
            return;
        };
        self.hold_fighters_on_ordeal_map();
        if let Some(i) = self.idx(ordeal.id) {
            self.settle_ordeal_life(&mut ordeal, i);
            self.seat_court(&ordeal, i);
            if self.pause.is_none() {
                self.step_crack(&mut ordeal, i);
                self.step_globe(&mut ordeal, i);
                self.step_perils(&mut ordeal, i);
                self.step_battery(&mut ordeal, i);
                self.step_shrine(&mut ordeal, i);
                self.step_hearth(&mut ordeal, i);
                self.step_moon(&mut ordeal, i);
                self.step_mirage(&mut ordeal, i);
                self.step_toll(&mut ordeal, i);
                self.step_bloom(&mut ordeal, i);
                self.step_court(&mut ordeal, i);
            }
        }
        self.ordeal = Some(ordeal);
    }

    fn settle_ordeal_life(&mut self, ordeal: &mut Ordeal, i: usize) {
        let f = &mut self.fighters[i];
        let unpaid = std::mem::take(&mut ordeal.unpaid);
        if !f.alive || f.life <= 0.0 {
            ordeal.life = f.life;
            return;
        }
        let hurt = unpaid > 0 || f.move_type == 'H' || f.state_giver.is_some();
        if hurt {
            let owed = ordeal.life - f32::from(unpaid) * ordeal.rite.blow_share() * f.life_max;
            f.life = f.life.min(owed.max(1.0)).max(ordeal.floor);
        } else {
            f.life = ordeal.life;
        }
        ordeal.life = f.life;
    }

    fn hold_fighters_on_ordeal_map(&mut self) {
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
