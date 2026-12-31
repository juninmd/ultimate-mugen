use crate::fighter::Fighter;
use crate::input::k;
use crate::matchs::LEGACY_FORM_COST;
use crate::potential::{
    PotentialLevel, FURY_COST, GIFT_TRANSFORMS, MAX_TRANSFORMS, POTENTIAL_COST,
};

pub const TAP_TICKS: i32 = 14;
pub const LATCH_TICKS: i32 = 240;
pub const WISH_TICKS: u8 = 45;
pub const DENIED_TICKS: u8 = 24;
const DIRECTIONS: u32 = k::U | k::D | k::L | k::R;
const ATTACKS: u32 = k::X | k::Y | k::Z | k::A | k::B | k::C | k::D2 | k::W | k::E;
const BOTTOM: f32 = 90.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Form(u8),
    Potential,
    Fury,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reach {
    Current,
    Ready,
    Missing(f32),
    Locked,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelOption {
    pub choice: Choice,
    pub cost: f32,
    pub reach: Reach,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FormWheel {
    pub open: bool,
    pub latched: bool,
    pub time: i32,
    pub pick: u8,
    pub denied: u8,
    pub wish: Option<(Choice, u8)>,
    aimed: bool,
    spent: bool,
    held: u32,
    swallow: u32,
}

pub fn slot_angle(slot: usize, slots: usize) -> f32 {
    BOTTOM + 360.0 * slot as f32 / slots.max(1) as f32
}

fn turn_between(a: f32, b: f32) -> f32 {
    let gap = (a - b).rem_euclid(360.0);
    gap.min(360.0 - gap)
}

fn aim_angle(bits: u32) -> Option<f32> {
    let side = (bits & k::R != 0) as i32 - (bits & k::L != 0) as i32;
    let down = (bits & k::D != 0) as i32 - (bits & k::U != 0) as i32;
    Some(match (side, down) {
        (1, 0) => 0.0,
        (1, 1) => 45.0,
        (0, 1) => 90.0,
        (-1, 1) => 135.0,
        (-1, 0) => 180.0,
        (-1, -1) => 225.0,
        (0, -1) => 270.0,
        (1, -1) => 315.0,
        _ => return None,
    })
}

pub fn slot_towards(bits: u32, slots: usize, pick: usize) -> usize {
    let Some(aim) = aim_angle(bits) else {
        return pick;
    };
    let gap = |slot: usize| turn_between(slot_angle(slot, slots), aim);
    let nearest = (0..slots).map(gap).fold(f32::MAX, f32::min);
    if gap(pick) <= nearest + 0.5 {
        return pick;
    }
    (0..slots)
        .find(|&slot| gap(slot) <= nearest + 0.5)
        .unwrap_or(pick)
}

impl Fighter {
    fn gift_slots(&self) -> usize {
        MAX_TRANSFORMS
            .saturating_sub(self.form_count())
            .min(GIFT_TRANSFORMS)
    }

    pub fn wheel_slots(&self) -> usize {
        1 + self.form_count() + self.gift_slots()
    }

    fn climb_cost(&self, form: usize) -> f32 {
        let forms = &self.base_def.forms;
        let from = self.form as usize;
        if forms.is_empty() {
            return LEGACY_FORM_COST * form.saturating_sub(from) as f32;
        }
        forms
            .iter()
            .take(form)
            .skip(from)
            .map(|form| form.cost)
            .sum()
    }

    pub fn wheel_option(&self, slot: usize) -> Option<WheelOption> {
        let own = self.form_count();
        let complete = self.form as usize >= own;
        let potential = &self.potential;
        let (choice, cost, open) = match slot.checked_sub(own + 1) {
            None if slot == self.form as usize => {
                return Some(WheelOption {
                    choice: Choice::Form(slot as u8),
                    cost: 0.0,
                    reach: Reach::Current,
                })
            }
            None => (Choice::Form(slot as u8), self.climb_cost(slot), true),
            Some(gift) if gift >= self.gift_slots() => return None,
            Some(0) => (
                Choice::Potential,
                self.power_max * POTENTIAL_COST,
                complete && potential.level == PotentialLevel::Idle && !potential.potential_used,
            ),
            Some(_) => (
                Choice::Fury,
                self.power_max * FURY_COST,
                complete && potential.level == PotentialLevel::Potential && !potential.fury_used,
            ),
        };
        let reach = if !open {
            Reach::Locked
        } else if self.power < cost {
            Reach::Missing(cost - self.power)
        } else {
            Reach::Ready
        };
        Some(WheelOption {
            choice,
            cost,
            reach,
        })
    }

    fn strongest_ready_slot(&self) -> usize {
        let current = self.form as usize;
        (current + 1..self.wheel_slots())
            .rev()
            .find(|&slot| {
                self.wheel_option(slot)
                    .is_some_and(|option| option.reach == Reach::Ready)
            })
            .unwrap_or(current)
    }

    pub(crate) fn sense_form_wheel(&mut self, bits: u32, live: bool) -> u32 {
        let live = live && self.alive && self.move_type != 'H';
        let mut wheel = self.wheel;
        let pressed = bits & !wheel.held;
        wheel.held = bits;
        wheel.denied = wheel.denied.saturating_sub(1);
        wheel.wish = wheel.wish.and_then(|(choice, ticks)| {
            (live && ticks > 0).then_some((choice, ticks.saturating_sub(1)))
        });
        let mut passed = bits & !k::T;
        if bits & k::T == 0 {
            wheel.spent = false;
        }
        if !wheel.open {
            wheel.swallow &= bits;
            passed &= !wheel.swallow;
            let free = self.ctrl || bits & k::S != 0 && self.move_type == 'I';
            if bits & k::T == 0 || wheel.spent || !live || !free || self.wheel_slots() < 2 {
                self.wheel = wheel;
                return passed;
            }
            (
                wheel.open,
                wheel.latched,
                wheel.aimed,
                wheel.spent,
                wheel.time,
            ) = (true, false, false, true, 0);
            wheel.pick = self.strongest_ready_slot() as u8;
        }
        if !live {
            wheel.open = false;
            self.wheel = wheel;
            return passed;
        }
        wheel.time += 1;
        if bits & DIRECTIONS != 0 {
            wheel.pick = slot_towards(bits, self.wheel_slots(), wheel.pick as usize) as u8;
            wheel.aimed = true;
        }
        let released = !wheel.latched && bits & k::T == 0;
        let quick_tap = released && !wheel.aimed && wheel.time <= TAP_TICKS;
        wheel.latched |= quick_tap;
        let confirmed = pressed & ATTACKS != 0
            || released && !quick_tap
            || wheel.latched && pressed & k::T != 0;
        if confirmed {
            (wheel.open, wheel.spent, wheel.swallow) = (false, true, bits & !DIRECTIONS);
            match self.wheel_option(wheel.pick as usize) {
                Some(option) if option.reach == Reach::Ready => {
                    wheel.wish = Some((option.choice, WISH_TICKS))
                }
                Some(option) if option.reach != Reach::Current => wheel.denied = DENIED_TICKS,
                _ => {}
            }
        } else if wheel.latched && wheel.time > LATCH_TICKS {
            wheel.open = false;
        }
        self.wheel = wheel;
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_form_sits_at_the_bottom_and_the_others_go_clockwise() {
        assert_eq!(
            (0..4).map(|slot| slot_angle(slot, 4)).collect::<Vec<_>>(),
            [90.0, 180.0, 270.0, 360.0]
        );
        assert_eq!(
            [k::D, k::L, k::U, k::R].map(|aim| slot_towards(aim, 4, 0)),
            [0, 1, 2, 3]
        );
        assert_eq!(
            [k::D, k::L, k::R].map(|aim| slot_towards(aim, 3, 0)),
            [0, 1, 2]
        );
        assert_eq!([k::D, k::U].map(|aim| slot_towards(aim, 2, 1)), [0, 1]);
    }

    #[test]
    fn every_slot_of_every_wheel_can_be_aimed_at() {
        let aims = [
            k::R,
            k::R | k::D,
            k::D,
            k::D | k::L,
            k::L,
            k::L | k::U,
            k::U,
            k::U | k::R,
        ];
        for slots in 2..=8 {
            for slot in 0..slots {
                assert!(
                    aims.iter()
                        .any(|&aim| slot_towards(aim, slots, slot) == slot),
                    "slot {slot} of {slots}"
                );
                assert!(
                    (0..slots).any(|from| aims
                        .iter()
                        .any(|&aim| slot_towards(aim, slots, from) == slot)),
                    "slot {slot} of {slots} can be reached"
                );
            }
        }
    }
}
