use crate::fighter::Fighter;
use crate::input::k;
use crate::matchs::Match;
use crate::super_jump::{FRESH_PRESS, TAP_GAP};

const STRIDE: f32 = 2.6;
const LEAP: f32 = 9.5;
const LEAP_TICKS: i32 = 14;
const LEAP_SAFE: i32 = 9;
const LEAP_REST: i32 = 26;
const RUN: i32 = 100;
const BACKDASH: i32 = 105;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Footwork {
    pub side: f32,
    pub leap: i32,
    rest: i32,
    dodge: bool,
    radial: i32,
    crouched: i32,
    spring: i32,
    jumping: bool,
}

impl Footwork {
    pub(crate) fn read(&mut self, bits: u32, facing: f32) {
        let axis =
            |plus: u32, minus: u32| i32::from(bits & plus != 0) - i32::from(bits & minus != 0);
        if self.leap == 0 {
            self.side = axis(k::LANE_DOWN, k::LANE_UP) as f32;
        }
        self.radial = axis(k::R, k::L) * if facing < 0.0 { -1 } else { 1 };
        self.dodge = bits & k::DODGE != 0;
        self.read_spring(bits);
    }

    fn read_spring(&mut self, bits: u32) {
        let low = if bits & k::MOTION != 0 {
            bits & k::D != 0
        } else {
            self.radial < 0
        };
        let jump = bits & k::JUMP != 0;
        self.spring = match (jump, self.jumping) {
            (true, false) if !low && self.crouched > 0 => FRESH_PRESS,
            (true, _) => (self.spring - 1).max(0),
            (false, _) => 0,
        };
        self.crouched = if low {
            TAP_GAP
        } else {
            (self.crouched - 1).max(0)
        };
        self.jumping = jump;
    }

    pub(crate) fn springs(&self) -> bool {
        self.spring > 0
    }
}

impl Fighter {
    pub(crate) fn free_feet(&self) -> bool {
        self.alive
            && self.ctrl
            && self.state_type == 'S'
            && self.move_type == 'I'
            && self.hit_pause == 0
            && self.hit_shake == 0
    }

    pub(crate) fn read_ring_buttons(&mut self, raw: u32) {
        if raw & k::MOTION != 0 {
            self.cmd
                .active
                .retain(|name| &**name != "holdup" && &**name != "holddown");
        }
        if raw & k::JUMP != 0 {
            self.cmd.active.insert("holdup".into());
        }
    }

    pub fn strafe(&self) -> f32 {
        if self.footwork.leap > 0 || self.free_feet() {
            self.footwork.side
        } else {
            0.0
        }
    }
}

impl Match {
    pub(super) fn walk_around(&mut self) {
        let held = self.pause.is_some() || !(1..=2).contains(&self.round_state);
        for i in self.root_indices() {
            let Some(rival) = self.enemy(i, 0) else {
                continue;
            };
            let free = self.fighters[i].free_feet() && !held;
            let f = &mut self.fighters[i];
            f.footwork.rest = (f.footwork.rest - 1).max(0);
            if f.footwork.leap > 0 && (f.move_type != 'I' || f.state_type != 'S') {
                f.footwork.leap = 0;
            }
            if f.footwork.leap == 0 && free && f.footwork.dodge && f.footwork.rest == 0 {
                self.begin_dodge(i);
            }
            let f = &mut self.fighters[i];
            let stride = if f.footwork.leap > 0 {
                f.footwork.leap -= 1;
                f.vel.x = 0.0;
                LEAP
            } else if free {
                STRIDE * f.passive_speed()
            } else {
                0.0
            };
            let side = f.footwork.side * stride * f.lscl;
            if side != 0.0 {
                self.step_around(i, rival, side);
            }
        }
    }

    fn begin_dodge(&mut self, i: usize) {
        let f = &mut self.fighters[i];
        f.footwork.rest = LEAP_REST;
        let state = if f.footwork.side != 0.0 || f.footwork.radial == 0 {
            0
        } else if f.footwork.radial > 0 {
            RUN
        } else {
            BACKDASH
        };
        if state != 0
            && (f.def.states.contains_key(&state) || self.common.states.contains_key(&state))
        {
            let own = self.fighters[i].def.clone();
            self.change_state(i, state, own);
            return;
        }
        if f.footwork.side == 0.0 {
            f.footwork.side = if f.id % 2 == 0 { 1.0 } else { -1.0 };
        }
        f.footwork.leap = LEAP_TICKS;
        f.unhittable = f.unhittable.max(LEAP_SAFE);
    }
}
