use super::*;

pub const CHANDELIER_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const CHANDELIER_FALL: i32 = 22;
pub const CHANDELIER_REST: i32 = 660;
const CHANDELIER_REACH: f32 = 58.0;
const CRASH_HALF: f32 = 105.0;
const CRASH_ROOF: f32 = 120.0;
const CRUSH: f32 = 210.0;
const TOSS: [f32; 2] = [3.6, -6.4];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chandelier {
    pub x: f32,
    pub falling: i32,
    pub rest: i32,
}

impl Match {
    pub(super) fn drop_chandeliers(&mut self, court: &mut Court, villain: usize) {
        for slot in 0..MAX_CHANDELIERS {
            let mut chandelier = court.chandeliers[slot];
            let x = chandelier.x;
            if chandelier.falling > 0 {
                chandelier.falling -= 1;
                if chandelier.falling == 0 {
                    chandelier.rest = CHANDELIER_REST;
                    self.crash_on_guards(court, x);
                }
            } else if chandelier.rest > 0 {
                chandelier.rest -= 1;
            } else if self.strikes_beside(x, CHANDELIER_REACH, villain) {
                chandelier.falling = CHANDELIER_FALL;
                self.events.push(Event::Ordeal(OrdealEvent::Loosened { x }));
            }
            court.chandeliers[slot] = chandelier;
        }
    }

    fn crash_on_guards(&mut self, court: &Court, x: f32) {
        self.shake_with_dir(14, 9.0, 4.2, 0.0, 0);
        self.events.push(Event::Ordeal(OrdealEvent::Crashed { x }));
        for i in 0..self.fighters.len() {
            let f = &self.fighters[i];
            let under = (f.pos.x - x).abs() <= CRASH_HALF && f.pos.y > -CRASH_ROOF;
            if under && f.alive && f.unhittable <= 0 && court.fields(f.id) {
                let push = if f.pos.x < x { -1.0 } else { 1.0 };
                self.fell_guard(i, push);
            }
        }
    }

    pub(in crate::matchs::ordeal) fn fell_guard(&mut self, i: usize, push: f32) {
        let f = &mut self.fighters[i];
        f.life = (f.life - CRUSH).max(0.0);
        f.alive = f.life > 0.0;
        f.bind = None;
        let facing = f.facing;
        self.launch_fighter(i, push * facing * TOSS[0], TOSS[1]);
    }
}
