use super::*;

pub const RAY_HEIGHT: f32 = 30.0;
pub const BLADE_ROOF: f32 = 170.0;
const HARM: f32 = 0.08;
const THROW: [f32; 2] = [3.8, -6.0];
const MAX_STRUCK: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerilKind {
    Ray,
    Blade,
    Bolt,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peril {
    pub kind: PerilKind,
    pub nature: Nature,
    pub x: f32,
    pub dir: f32,
    pub delay: i32,
    pub warn: i32,
    pub age: i32,
    struck: [u32; MAX_STRUCK],
}

impl Peril {
    pub(super) fn new(rite: Rite, kind: PerilKind, delay: i32) -> Self {
        let nature = rite.nature(kind);
        Peril {
            kind,
            nature,
            x: 0.0,
            dir: 1.0,
            delay: delay.max(1),
            warn: nature.warn,
            age: 0,
            struck: [0; MAX_STRUCK],
        }
    }

    pub fn warning(&self) -> f32 {
        1.0 - self.warn as f32 / self.nature.warn as f32
    }

    pub fn loose(&self) -> bool {
        self.delay == 0 && self.warn == 0
    }

    pub fn ahead_of(&self, x: f32) -> f32 {
        (x - self.x) * self.dir
    }

    fn over(&self) -> bool {
        self.age >= self.nature.ticks
    }

    pub fn bites(&self) -> bool {
        self.loose() && self.age <= self.nature.bite
    }

    fn touches(&self, f: &Fighter) -> bool {
        let gap = (f.pos.x - self.x).abs();
        match self.kind {
            PerilKind::Ray => gap <= self.nature.half && f.pos.y > -RAY_HEIGHT,
            PerilKind::Blade => {
                gap <= self.nature.half && f.state_type != 'C' && f.pos.y > -BLADE_ROOF
            }
            PerilKind::Bolt => gap <= self.nature.half && self.bites(),
        }
    }

    fn strikes_once(&mut self, id: u32) -> bool {
        let Some(slot) = self
            .struck
            .iter()
            .position(|&struck| struck == 0 || struck == id)
        else {
            return false;
        };
        let first = self.struck[slot] == 0;
        self.struck[slot] = id;
        first
    }
}

impl Match {
    pub(super) fn step_perils(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if self.round_state != 2 || !self.fighters[villain].alive {
            ordeal.perils = Default::default();
            return;
        }
        self.plan_volley(ordeal, villain);
        for slot in 0..ordeal.perils.len() {
            let Some(mut peril) = ordeal.perils[slot].take() else {
                continue;
            };
            if peril.delay > 0 {
                peril.delay -= 1;
                if peril.delay == 0 && !self.place_peril(ordeal.rite, &mut peril, villain) {
                    continue;
                }
            } else if peril.warn > 0 {
                peril.warn -= 1;
                if peril.warn == 0 {
                    self.events.push(Event::Ordeal(OrdealEvent::Loosed {
                        kind: peril.kind,
                        x: peril.x,
                    }));
                }
            } else {
                peril.age += 1;
                peril.x += peril.dir * peril.nature.sweep;
                self.peril_bites(ordeal, &mut peril, villain);
                self.vent_cracks(ordeal, &peril, villain);
            }
            if !peril.over() {
                ordeal.perils[slot] = Some(peril);
            }
        }
    }

    fn peril_bites(&mut self, ordeal: &Ordeal, peril: &mut Peril, villain: usize) {
        for i in 0..self.fighters.len() {
            let f = &self.fighters[i];
            let guard = ordeal.court.fields(f.id);
            let spared = !(guard || self.stands_against(i, villain))
                || f.unhittable > 0
                || f.move_type == 'H'
                || f.state_type == 'L';
            if spared || !peril.touches(f) || !peril.strikes_once(f.id) {
                continue;
            }
            let push = match peril.kind {
                PerilKind::Bolt if f.pos.x < peril.x => -1.0,
                PerilKind::Bolt => 1.0,
                _ => peril.dir,
            };
            if guard {
                self.fell_guard(i, push);
                continue;
            }
            let f = &mut self.fighters[i];
            let (fighter, x) = (f.id, f.pos.x);
            f.life = (f.life - f.life_max * HARM).max(f.life.min(1.0));
            if ordeal.rite != Rite::Court {
                f.bind = None;
                let facing = f.facing;
                self.launch_fighter(i, push * facing * THROW[0], THROW[1]);
            }
            self.shake_with_dir(8, 6.0, 3.6, 0.0, 0);
            self.events.push(Event::Ordeal(OrdealEvent::Struck {
                kind: peril.kind,
                fighter,
                x,
            }));
        }
    }

    pub(super) fn stands_against(&self, i: usize, villain: usize) -> bool {
        let f = &self.fighters[i];
        !f.is_helper
            && !f.destroyed
            && f.alive
            && !f.ikemen.standby
            && f.faction != self.fighters[villain].faction
    }
}
