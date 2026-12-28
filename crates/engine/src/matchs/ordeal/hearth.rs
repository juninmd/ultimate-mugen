use super::*;

pub const MAX_FIRES: usize = 3;
pub const FIRE_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const HEAT_FULL: i32 = 840;
pub const KINDLED: i32 = 420;
pub const NUMB: i32 = 200;
pub const MANTLE: i32 = 5;
pub const SNUFFED_TICKS: i32 = 540;
pub const FROZEN_TICKS: i32 = 84;
const MAX_BODIES: usize = 8;
const FIRE_REACH: f32 = 92.0;
const STRIKE_REACH: f32 = 72.0;
const WARMTH: i32 = 9;
const STILL: f32 = 0.4;
const BLOW_COST: i32 = 46;
const BLOW_REST: i32 = 11;
const THAWED: i32 = 330;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fire {
    pub x: f32,
    pub out: i32,
}

impl Fire {
    pub fn burns(&self) -> bool {
        self.out == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Body {
    heat: i32,
    ice: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hearth {
    fires: [Fire; MAX_FIRES],
    bodies: [Body; MAX_BODIES],
    pub mantle: i32,
    rest: i32,
    lit: bool,
}

impl Hearth {
    pub(super) fn of(rite: Rite) -> Self {
        let mut hearth = Hearth {
            fires: Default::default(),
            bodies: [Body {
                heat: HEAT_FULL,
                ice: 0,
            }; MAX_BODIES],
            mantle: MANTLE,
            rest: 0,
            lit: rite == Rite::Whiteout,
        };
        for (slot, fire) in hearth.fires.iter_mut().enumerate() {
            fire.x = (slot as f32 - (MAX_FIRES - 1) as f32 / 2.0) * FIRE_STEP;
        }
        hearth
    }

    pub fn fires(&self) -> &[Fire] {
        if self.lit {
            &self.fires
        } else {
            &[]
        }
    }

    pub fn heat(&self, slot: usize) -> Option<i32> {
        self.bodies
            .get(slot)
            .filter(|_| self.lit)
            .map(|body| body.heat)
    }

    pub fn blazes(&self, slot: usize) -> bool {
        self.heat(slot).is_some_and(|heat| heat > KINDLED)
    }

    pub fn frozen(&self, slot: usize) -> bool {
        self.lit && self.bodies.get(slot).is_some_and(|body| body.ice > 0)
    }

    pub fn melted(&self) -> f32 {
        if self.lit {
            (MANTLE - self.mantle) as f32 / MANTLE as f32
        } else {
            0.0
        }
    }
}

impl Match {
    pub(super) fn burn_mantle(&mut self, a: usize, villain: usize) -> bool {
        if self.fighters[a].is_helper || !self.stands_against(a, villain) {
            return false;
        }
        let Some(ordeal) = self.ordeal.as_mut() else {
            return false;
        };
        let whole = ordeal.crack == 0 && ordeal.recoil == 0 && ordeal.hearth.mantle > 0;
        let hearth = &mut ordeal.hearth;
        if !whole || !hearth.blazes(a) {
            return false;
        }
        if hearth.rest == 0 {
            hearth.rest = BLOW_REST;
            hearth.bodies[a].heat -= BLOW_COST;
            hearth.mantle -= 1;
            let (x, left) = (self.fighters[villain].pos.x, hearth.mantle);
            self.events
                .push(Event::Ordeal(OrdealEvent::Chipped { x, left }));
        }
        true
    }

    pub(super) fn step_hearth(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.hearth.lit || self.round_state != 2 {
            return;
        }
        ordeal.hearth.rest = (ordeal.hearth.rest - 1).max(0);
        if ordeal.hearth.mantle <= 0 {
            self.crack_open(ordeal, villain);
            if ordeal.crack > 0 {
                ordeal.hearth.mantle = MANTLE;
            }
        }
        for slot in 0..MAX_FIRES {
            let fire = ordeal.hearth.fires[slot];
            ordeal.hearth.fires[slot] = self.step_fire(ordeal, fire, villain);
        }
        for i in 0..self.fighters.len().min(MAX_BODIES) {
            if self.stands_against(i, villain) {
                let fires = ordeal.hearth.fires;
                let body = ordeal.hearth.bodies[i];
                ordeal.hearth.bodies[i] = self.step_body(&fires, body, i);
            }
        }
    }

    fn step_fire(&mut self, ordeal: &Ordeal, mut fire: Fire, villain: usize) -> Fire {
        let x = fire.x;
        if fire.burns() {
            let blown = ordeal.live_perils().any(|peril| {
                peril.kind == PerilKind::Blade
                    && peril.loose()
                    && (peril.x - x).abs() <= peril.nature.sweep
            });
            if blown {
                fire.out = SNUFFED_TICKS;
                self.events.push(Event::Ordeal(OrdealEvent::Doused { x }));
            }
            return fire;
        }
        fire.out -= 1;
        if self.strikes_beside(x, STRIKE_REACH, villain) {
            fire.out = 0;
        }
        if fire.burns() {
            self.events.push(Event::Ordeal(OrdealEvent::Lit { x }));
        }
        fire
    }

    fn step_body(&mut self, fires: &[Fire], mut body: Body, i: usize) -> Body {
        let f = &self.fighters[i];
        let (fighter, x) = (f.id, f.pos.x);
        if body.ice > 0 {
            body.ice -= 1;
            let held = f.state_no == ENGINE_STATE_BOSS_STUN;
            if body.ice == 0 || !held {
                body = Body {
                    heat: THAWED,
                    ice: 0,
                };
                if held {
                    self.release_boss(i);
                }
            }
            return body;
        }
        let warm = fires
            .iter()
            .any(|fire| fire.burns() && (fire.x - x).abs() <= FIRE_REACH);
        let cold = body.heat <= KINDLED;
        body.heat = if warm {
            (body.heat + WARMTH).min(HEAT_FULL)
        } else {
            let idle = f.state_type != 'A' && f.vel.x.abs() < STILL && f.move_type == 'I';
            (body.heat - 1 - i32::from(idle)).max(0)
        };
        if cold && body.heat > KINDLED {
            self.events
                .push(Event::Ordeal(OrdealEvent::Kindled { fighter, x }));
        }
        if body.heat == 0 && f.ctrl && f.state_type != 'A' && f.unhittable == 0 {
            body.ice = FROZEN_TICKS;
            self.hold_boss_stunned(i);
            self.events
                .push(Event::Ordeal(OrdealEvent::Frozen { fighter, x }));
        }
        body
    }
}
