use super::*;

pub const MAX_GUNS: usize = 6;
pub const GUN_STEP: f32 = super::ARENA_HALF_WIDTH;
pub const FUSE_TICKS: i32 = 26;
pub const RELOAD_TICKS: i32 = 600;
pub const SHOT_HIGH: f32 = 58.0;
const GUN_REACH: f32 = 70.0;
const SHOT_SPEED: f32 = 21.0;
const SHOT_LIFE: i32 = 44;
const SHOT_HALF: f32 = 46.0;
const SHOT_ROOF: f32 = 130.0;
const MAX_SHOTS: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gun {
    pub x: f32,
    pub fuse: i32,
    pub reload: i32,
}

impl Gun {
    pub fn ready(&self) -> bool {
        self.fuse == 0 && self.reload == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub x: f32,
    pub dir: f32,
    pub age: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Battery {
    guns: [Gun; MAX_GUNS],
    shots: [Option<Shot>; MAX_SHOTS],
    armed: bool,
}

impl Battery {
    pub(super) fn of(rite: Rite) -> Self {
        let mut battery = Battery {
            armed: rite == Rite::Deck,
            ..Battery::default()
        };
        for (slot, gun) in battery.guns.iter_mut().enumerate() {
            gun.x = (slot as f32 - (MAX_GUNS - 1) as f32 / 2.0) * GUN_STEP;
        }
        battery
    }

    pub fn guns(&self) -> &[Gun] {
        if self.armed {
            &self.guns
        } else {
            &[]
        }
    }

    pub fn shots(&self) -> impl Iterator<Item = &Shot> {
        self.shots.iter().flatten()
    }
}

impl Match {
    pub(super) fn step_battery(&mut self, ordeal: &mut Ordeal, villain: usize) {
        if !ordeal.battery.armed || self.round_state != 2 {
            return;
        }
        for slot in 0..MAX_GUNS {
            let gun = ordeal.battery.guns[slot];
            ordeal.battery.guns[slot] = self.step_gun(&mut ordeal.battery, gun, villain);
        }
        for slot in 0..MAX_SHOTS {
            let Some(mut shot) = ordeal.battery.shots[slot].take() else {
                continue;
            };
            shot.age += 1;
            shot.x += shot.dir * SHOT_SPEED;
            let v = &self.fighters[villain];
            let hits = (v.pos.x - shot.x).abs() <= SHOT_HALF && v.pos.y > -SHOT_ROOF;
            if hits {
                self.crack_open(ordeal, villain);
            } else if shot.age < SHOT_LIFE {
                ordeal.battery.shots[slot] = Some(shot);
            }
        }
    }

    fn step_gun(&mut self, battery: &mut Battery, mut gun: Gun, villain: usize) -> Gun {
        if gun.reload > 0 {
            gun.reload -= 1;
        } else if gun.fuse > 0 {
            gun.fuse -= 1;
            if gun.fuse == 0 {
                gun.reload = RELOAD_TICKS;
                self.fire(battery, gun.x, villain);
            }
        } else if self.strikes_beside(gun.x, GUN_REACH, villain) {
            gun.fuse = FUSE_TICKS;
            self.events
                .push(Event::Ordeal(OrdealEvent::Lit { x: gun.x }));
        }
        gun
    }

    fn fire(&mut self, battery: &mut Battery, x: f32, villain: usize) {
        let dir = if self.fighters[villain].pos.x < x {
            -1.0
        } else {
            1.0
        };
        if let Some(slot) = battery.shots.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(Shot { x, dir, age: 0 });
        }
        self.shake_with_dir(6, 4.0, 3.0, 0.0, 0);
        self.events
            .push(Event::Ordeal(OrdealEvent::Fired { x, dir }));
    }

    pub(super) fn strikes_beside(&self, x: f32, reach: f32, villain: usize) -> bool {
        (0..self.fighters.len()).any(|i| {
            let f = &self.fighters[i];
            f.move_type == 'A'
                && f.pos.y > -SHOT_ROOF
                && (f.pos.x - x).abs() <= reach
                && self.stands_against(i, villain)
        })
    }
}
