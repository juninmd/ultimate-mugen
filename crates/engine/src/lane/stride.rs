use super::LaneRules;
use crate::fighter::Fighter;
use crate::input::k;
use crate::matchs::StageInfo;

pub const WALK: f32 = 1.95;
pub const STEP: f32 = 8.0;
const AIR_SHARE: f32 = 0.78;
const HOP: f32 = 3.2;
const HOP_TICKS: i32 = 10;
const HOP_SAFE: i32 = 12;
const HOP_REST: i32 = 18;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stride {
    held: i8,
    toward: i8,
    owed: f32,
    hop: i32,
    rest: i32,
    dodging: bool,
    pub ticks: i32,
    pub steering: bool,
}

impl Stride {
    pub fn hopping(&self) -> bool {
        self.hop > 0
    }

    pub fn walking(&self) -> bool {
        self.ticks > 0
    }

    fn read(&mut self, bits: u32) {
        let axis = i8::from(bits & k::LANE_DOWN != 0) - i8::from(bits & k::LANE_UP != 0);
        if axis != 0 && axis != self.held {
            self.owed = STEP;
        }
        self.held = axis;
        if axis != 0 {
            self.toward = axis;
        }
    }

    fn begin_hop(&mut self, roomier: i8) {
        self.toward = if self.held != 0 { self.held } else { roomier };
        self.hop = HOP_TICKS;
        self.rest = HOP_REST;
        self.owed = 0.0;
    }

    fn advance(&mut self) -> f32 {
        if self.hop > 0 {
            self.hop -= 1;
            return HOP;
        }
        if self.held == 0 && self.owed <= 0.0 {
            return 0.0;
        }
        let pace = if self.held == 0 {
            WALK.min(self.owed)
        } else {
            WALK
        };
        self.owed = (self.owed - pace).max(0.0);
        pace
    }

    fn halt(&mut self) {
        self.owed = 0.0;
        self.hop = 0;
        self.ticks = 0;
    }
}

impl Fighter {
    pub(crate) fn lane_step(&mut self, bits: &mut u32, rules: &LaneRules, stage: &StageInfo) {
        self.stride.steering = *bits & k::MOTION != 0;
        self.stride.rest = (self.stride.rest - 1).max(0);
        if rules.is_scrolling(stage) {
            if self.side == 0 {
                self.stride.read(*bits);
                let reach =
                    self.stride.advance() * f32::from(self.stride.toward) * self.passive_speed();
                let before = self.lane;
                self.lane = crate::clamp::ordered(before + reach, rules.far, rules.near);
                self.stride.ticks = if self.lane == before {
                    0
                } else {
                    self.stride.ticks + 1
                };
                *bits = k::R;
                self.facing = 1.0;
            } else {
                self.stride.halt();
                *bits = 0;
                self.ctrl = false;
            }
            return;
        }
        let airborne = self.state_type == 'A';
        if self.stride.steering && airborne {
            let climbs = if *bits & k::JUMP != 0 { k::U } else { 0 };
            *bits = *bits & !(k::U | k::MOTION | k::JUMP) | climbs;
        }
        let dodge = *bits & k::DODGE != 0;
        let fresh_dodge = dodge && !self.stride.dodging;
        self.stride.dodging = dodge;
        self.stride.read(*bits);
        if !self.ctrl || !self.alive || self.hit_pause > 0 || self.move_type != 'I' {
            self.stride.halt();
            return;
        }
        if self.side == 0 && self.free_feet() {
            let left = *bits & k::L != 0;
            let right = *bits & k::R != 0;
            if left && !right {
                self.facing = -1.0;
            } else if right && !left {
                self.facing = 1.0;
            }
        }
        if fresh_dodge && self.stride.rest == 0 && self.free_feet() {
            let roomier = if self.lane - rules.far > rules.near - self.lane {
                -1
            } else {
                1
            };
            self.stride.begin_hop(roomier);
            self.unhittable = self.unhittable.max(HOP_SAFE);
        }
        let share = if airborne { AIR_SHARE } else { 1.0 };
        let pace = self.stride.advance() * share * self.passive_speed();
        let reach = pace * f32::from(self.stride.toward);
        let before = self.lane;
        self.lane = crate::clamp::ordered(before + reach, rules.far, rules.near);
        self.stride.ticks = if self.lane == before {
            0
        } else {
            self.stride.ticks + 1
        };
    }
}
