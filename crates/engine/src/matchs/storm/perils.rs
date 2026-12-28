use super::*;

pub const RAY_HEIGHT: f32 = 30.0;
pub const BLADE_ROOF: f32 = 170.0;
pub const BOLT_HALF: f32 = 40.0;
pub(super) const WAVE_WARN: i32 = 56;
pub(super) const BOLT_WARN: i32 = 38;
const WAVE_HALF: f32 = 28.0;
const WAVE_SPEED: f32 = 6.5;
const WAVE_TICKS: i32 = 140;
const BOLT_TICKS: i32 = 14;
const BOLT_BITE: i32 = 4;
const HARM: f32 = 0.08;
const THROW: [f32; 2] = [3.8, -6.0];
const MAX_STRUCK: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerilKind {
    Ray,
    Blade,
    Bolt,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peril {
    pub kind: PerilKind,
    pub x: f32,
    pub dir: f32,
    pub delay: i32,
    pub warn: i32,
    pub age: i32,
    struck: [u32; MAX_STRUCK],
}

impl Peril {
    pub(super) fn new(kind: PerilKind, delay: i32) -> Self {
        let warn = if kind == PerilKind::Bolt {
            BOLT_WARN
        } else {
            WAVE_WARN
        };
        Peril {
            kind,
            x: 0.0,
            dir: 1.0,
            delay: delay.max(1),
            warn,
            age: 0,
            struck: [0; MAX_STRUCK],
        }
    }

    pub fn warning(&self) -> f32 {
        let full = if self.kind == PerilKind::Bolt {
            BOLT_WARN
        } else {
            WAVE_WARN
        };
        1.0 - self.warn as f32 / full as f32
    }

    pub fn loose(&self) -> bool {
        self.delay == 0 && self.warn == 0
    }

    pub fn ahead_of(&self, x: f32) -> f32 {
        (x - self.x) * self.dir
    }

    fn over(&self) -> bool {
        self.age
            >= if self.kind == PerilKind::Bolt {
                BOLT_TICKS
            } else {
                WAVE_TICKS
            }
    }

    fn touches(&self, f: &Fighter) -> bool {
        let gap = (f.pos.x - self.x).abs();
        match self.kind {
            PerilKind::Ray => gap <= WAVE_HALF && f.pos.y > -RAY_HEIGHT,
            PerilKind::Blade => gap <= WAVE_HALF && f.state_type != 'C' && f.pos.y > -BLADE_ROOF,
            PerilKind::Bolt => gap <= BOLT_HALF && self.age <= BOLT_BITE,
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
    pub(super) fn step_perils(&mut self, storm: &mut Storm, villain: usize) {
        if self.round_state != 2 || !self.fighters[villain].alive {
            storm.perils = Default::default();
            return;
        }
        self.plan_volley(storm, villain);
        for slot in 0..storm.perils.len() {
            let Some(mut peril) = storm.perils[slot].take() else {
                continue;
            };
            if peril.delay > 0 {
                peril.delay -= 1;
                if peril.delay == 0 && !self.place_peril(&mut peril, villain) {
                    continue;
                }
            } else if peril.warn > 0 {
                peril.warn -= 1;
                if peril.warn == 0 {
                    self.events.push(Event::Storm(StormEvent::Loosed {
                        kind: peril.kind,
                        x: peril.x,
                    }));
                }
            } else {
                peril.age += 1;
                if peril.kind != PerilKind::Bolt {
                    peril.x += peril.dir * WAVE_SPEED;
                }
                self.peril_bites(&mut peril, villain);
            }
            if !peril.over() {
                storm.perils[slot] = Some(peril);
            }
        }
    }

    fn peril_bites(&mut self, peril: &mut Peril, villain: usize) {
        for i in 0..self.fighters.len() {
            let f = &self.fighters[i];
            let spared = !self.stands_against(i, villain)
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
            let f = &mut self.fighters[i];
            let (fighter, x) = (f.id, f.pos.x);
            f.life = (f.life - f.life_max * HARM).max(f.life.min(1.0));
            f.bind = None;
            let facing = f.facing;
            self.launch_fighter(i, push * facing * THROW[0], THROW[1]);
            self.shake_with_dir(8, 6.0, 3.6, 0.0, 0);
            self.events.push(Event::Storm(StormEvent::Struck {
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
