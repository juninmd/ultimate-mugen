use super::*;

pub const MAX_IMAGES: usize = 3;
pub const IMAGE_STEP: f32 = 170.0;
pub const MAX_LAMPS: usize = 3;
pub const LAMP_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const LAMP_REST: i32 = 900;
pub const CLARITY_TICKS: i32 = 210;
const IMAGE_REACH: f32 = 60.0;
const LAMP_REACH: f32 = 70.0;
const POP_REST: i32 = 24;
const POP_HARM: f32 = 0.08;
const POP_THROW: [f32; 2] = [4.2, -6.0];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lamp {
    pub x: f32,
    pub rest: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mirage {
    gaps: [Option<f32>; MAX_IMAGES],
    lamps: [Lamp; MAX_LAMPS],
    pub clarity: i32,
    rest: i32,
    found: bool,
    dealt: bool,
    woven: bool,
}

impl Mirage {
    pub(super) fn of(rite: Rite) -> Self {
        let mut mirage = Mirage {
            woven: rite == Rite::Mirage,
            ..Mirage::default()
        };
        for (slot, lamp) in mirage.lamps.iter_mut().enumerate() {
            lamp.x = (slot as f32 - (MAX_LAMPS - 1) as f32 / 2.0) * LAMP_STEP;
        }
        mirage
    }

    pub fn gaps(&self) -> impl Iterator<Item = f32> + '_ {
        self.gaps.iter().flatten().copied()
    }

    pub fn lamps(&self) -> &[Lamp] {
        if self.woven {
            &self.lamps
        } else {
            &[]
        }
    }

    pub fn shattered(&self) -> f32 {
        if self.woven && self.dealt {
            1.0 - self.gaps().count() as f32 / MAX_IMAGES as f32
        } else {
            0.0
        }
    }

    fn deal(&mut self, seat: usize) {
        for (slot, gap) in self.gaps.iter_mut().enumerate() {
            let lane = if slot < seat { slot } else { slot + 1 };
            *gap = Some((lane as f32 - seat as f32) * IMAGE_STEP);
        }
        self.found = false;
        self.dealt = true;
    }
}

impl Match {
    pub(super) fn unmask(&mut self, a: usize, villain: usize) -> bool {
        if self.fighters[a].is_helper || !self.stands_against(a, villain) {
            return false;
        }
        let Some(ordeal) = self.ordeal.as_mut() else {
            return false;
        };
        let hidden = ordeal.mirage.woven && ordeal.crack == 0 && ordeal.recoil == 0;
        ordeal.mirage.found |= hidden;
        hidden
    }

    pub(super) fn step_mirage(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.mirage.woven || self.round_state != 2 {
            return;
        }
        ordeal.mirage.rest = (ordeal.mirage.rest - 1).max(0);
        ordeal.mirage.clarity = (ordeal.mirage.clarity - 1).max(0);
        for slot in 0..MAX_LAMPS {
            let lamp = ordeal.mirage.lamps[slot];
            ordeal.mirage.lamps[slot] = self.step_lamp(&mut ordeal.mirage, lamp, villain);
        }
        if ordeal.mirage.found {
            self.crack_open(ordeal, villain);
            ordeal.mirage.found = false;
        }
        if ordeal.crack > 0 || ordeal.recoil > 0 {
            ordeal.mirage.gaps = [None; MAX_IMAGES];
            ordeal.mirage.dealt = false;
            return;
        }
        if !ordeal.mirage.dealt {
            let seat = (self.random() * (MAX_IMAGES + 1) as f32) as usize % (MAX_IMAGES + 1);
            ordeal.mirage.deal(seat);
            ordeal.mirage.clarity = 0;
            let x = self.fighters[villain].pos.x;
            self.events.push(Event::Ordeal(OrdealEvent::Dealt { x }));
        }
        self.keep_images_on_map(&mut ordeal.mirage, villain);
        if ordeal.mirage.rest == 0 {
            self.pop_image(&mut ordeal.mirage, villain);
        }
    }

    fn keep_images_on_map(&self, mirage: &mut Mirage, villain: usize) {
        let x = self.fighters[villain].pos.x;
        let edge = self.arena_half - EDGE_ROOM;
        let lap = IMAGE_STEP * (MAX_IMAGES + 1) as f32;
        for gap in mirage.gaps.iter_mut().flatten() {
            if x + *gap > edge {
                *gap -= lap;
            } else if x + *gap < -edge {
                *gap += lap;
            }
        }
    }

    fn pop_image(&mut self, mirage: &mut Mirage, villain: usize) {
        let own = self.fighters[villain].pos.x;
        for slot in 0..MAX_IMAGES {
            let Some(gap) = mirage.gaps[slot] else {
                continue;
            };
            let x = own + gap;
            let striker = (0..self.fighters.len()).find(|&i| {
                let f = &self.fighters[i];
                let ahead = (x - f.pos.x) * f.facing;
                f.move_type == 'A'
                    && (-IMAGE_REACH / 2.0..=IMAGE_REACH).contains(&ahead)
                    && self.stands_against(i, villain)
            });
            let Some(i) = striker else {
                continue;
            };
            mirage.gaps[slot] = None;
            mirage.rest = POP_REST;
            self.events.push(Event::Ordeal(OrdealEvent::Popped { x }));
            self.image_bursts(x, i);
            return;
        }
    }

    fn image_bursts(&mut self, x: f32, i: usize) {
        let f = &mut self.fighters[i];
        if f.unhittable > 0 {
            return;
        }
        f.life = (f.life - f.life_max * POP_HARM).max(f.life.min(1.0));
        f.bind = None;
        let side = if f.pos.x < x { -1.0 } else { 1.0 };
        let facing = f.facing;
        self.launch_fighter(i, side * facing * POP_THROW[0], POP_THROW[1]);
        self.shake_with_dir(10, 7.0, 3.4, 0.0, 0);
    }

    fn step_lamp(&mut self, mirage: &mut Mirage, mut lamp: Lamp, villain: usize) -> Lamp {
        if lamp.rest > 0 {
            lamp.rest -= 1;
        } else if mirage.clarity == 0
            && mirage.dealt
            && self.strikes_beside(lamp.x, LAMP_REACH, villain)
        {
            lamp.rest = LAMP_REST;
            mirage.clarity = CLARITY_TICKS;
            self.events
                .push(Event::Ordeal(OrdealEvent::Lit { x: lamp.x }));
        }
        lamp
    }
}
