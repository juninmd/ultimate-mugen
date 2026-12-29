use super::*;

pub const GLOBE_REACH: f32 = 440.0;
pub const GLOBE_TICKS: i32 = 40;
pub(super) const RECOIL_TICKS: i32 = 14;
const SHIELD_TICKS: i32 = 50;
const SHOVE: [f32; 2] = [9.0, -7.5];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Globe {
    pub x: f32,
    pub y: f32,
    pub age: i32,
}

impl Match {
    pub(super) fn step_globe(&mut self, ordeal: &mut Ordeal, i: usize) {
        ordeal.globe = ordeal
            .globe
            .map(|globe| Globe {
                age: globe.age + 1,
                ..globe
            })
            .filter(|globe| globe.age < GLOBE_TICKS);
        if ordeal.recoil == 0 || !self.fighters[i].alive {
            return;
        }
        ordeal.recoil -= 1;
        self.fighters[i].unhittable = self.fighters[i].unhittable.max(2);
        if ordeal.recoil == 0 {
            self.release_globe(ordeal, i);
        }
    }

    fn release_globe(&mut self, ordeal: &mut Ordeal, i: usize) {
        self.regain_control(i);
        let (id, faction, x, y) = {
            let f = &self.fighters[i];
            (f.id, f.faction, f.pos.x, f.pos.y)
        };
        for foe in 0..self.fighters.len() {
            let f = &mut self.fighters[foe];
            let away = f.pos.x - x;
            if f.is_helper
                || !f.alive
                || f.faction == faction
                || f.ikemen.standby
                || away.abs() > GLOBE_REACH
            {
                continue;
            }
            let side = if away < 0.0 { -1.0 } else { 1.0 };
            f.bind = None;
            f.hit_pause = 0;
            f.hit_shake = 0;
            f.facing = -side;
            self.launch_fighter(foe, -SHOVE[0], SHOVE[1]);
        }
        ordeal.taken = 0;
        ordeal.crack = 0;
        ordeal.floor = 0.0;
        ordeal.globe = Some(Globe { x, y, age: 0 });
        ordeal.rest = ordeal.rest.min(volley::REST_AFTER_GLOBE);
        self.shake_with_dir(16, 9.0, 3.0, 0.0, 0);
        self.events
            .push(Event::Ordeal(OrdealEvent::Globe { fighter: id, x }));
    }

    pub(in crate::matchs) fn regain_control(&mut self, i: usize) {
        let own = self.fighters[i].def.clone();
        self.change_state(i, 0, own);
        let f = &mut self.fighters[i];
        f.state_giver = None;
        f.bind = None;
        f.asserts = 0;
        f.sprite_transform = None;
        f.hit_pause = 0;
        f.hit_shake = 0;
        f.vel = V2::default();
        f.ctrl = true;
        f.unhittable = SHIELD_TICKS;
    }
}
