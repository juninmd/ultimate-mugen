use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use ume_engine::fighter::Fighter;
use ume_engine::form_wheel::slot_angle;

const MOST_SLOTS: usize = 10;
const OPENING_TICKS: f32 = 11.0;
const FOLLOW: f32 = 0.3;

#[derive(Clone, Copy, Default)]
pub(super) struct Motion {
    pub clock: f32,
    pub open: f32,
    pub aim: f32,
    swell: [f32; MOST_SLOTS],
    last: i32,
}

thread_local! {
    static MOTIONS: RefCell<[Motion; 2]> = const { RefCell::new([Motion { clock: 0.0, open: 0.0, aim: 0.0, swell: [0.0; MOST_SLOTS], last: 0 }; 2]) };
}

fn overshoot(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * t * t * t + 1.4 * t * t
}

fn nearest_turn(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

impl Motion {
    fn step(&mut self, pick: usize, slots: usize, ticks: i32, still: bool) {
        let goal = slot_angle(pick, slots).to_radians();
        let fresh = ticks <= 1 || ticks < self.last;
        let k = if fresh || still {
            1.0
        } else {
            1.0 - (-FOLLOW * (ticks - self.last) as f32).exp()
        };
        self.last = ticks;
        self.clock = if still { 0.0 } else { ticks as f32 / 60.0 };
        self.open = if still {
            1.0
        } else {
            overshoot(ticks as f32 / OPENING_TICKS)
        };
        self.aim += nearest_turn(self.aim, goal) * k;
        for (slot, swell) in self.swell.iter_mut().enumerate() {
            let goal = f32::from(u8::from(slot == pick));
            *swell += (goal - *swell) * k;
        }
    }

    pub(super) fn swell(&self, slot: usize) -> f32 {
        self.swell.get(slot).copied().unwrap_or(0.0)
    }
}

pub(super) fn advance(side: usize, f: &Fighter, slots: usize) -> Motion {
    let still = crate::tweaks::current().reduce_motion;
    MOTIONS.with(|motions| {
        let motion = &mut motions.borrow_mut()[side.min(1)];
        motion.step(f.wheel.pick as usize, slots, f.wheel.time, still);
        *motion
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_opens_with_a_small_bounce_and_settles_at_full_size() {
        let mut motion = Motion::default();
        let sizes: Vec<f32> = (1..=20)
            .map(|tick| {
                motion.step(1, 4, tick, false);
                motion.open
            })
            .collect();
        assert!(
            sizes[0] < 0.6
                && sizes.iter().any(|&size| size > 1.01)
                && sizes.iter().all(|&size| size < 1.2),
            "{sizes:?}"
        );
        assert_eq!(sizes[19], 1.0);
    }

    #[test]
    fn the_pointer_takes_the_short_way_and_the_pick_swells_alone() {
        let mut motion = Motion::default();
        motion.step(3, 4, 1, false);
        let start = motion.aim;
        for tick in 2..60 {
            motion.step(0, 4, tick, false);
            assert!(
                (motion.aim - start).abs() <= TAU / 4.0 + 1e-3,
                "went the long way round"
            );
        }
        assert!(motion.swell(0) > 0.99 && motion.swell(3) < 0.01);
        assert_eq!(motion.swell(99), 0.0);
    }

    #[test]
    fn reduce_motion_shows_the_final_picture_at_once() {
        let mut motion = Motion::default();
        motion.step(2, 4, 1, true);
        assert_eq!(
            (motion.open, motion.clock, motion.swell(2)),
            (1.0, 0.0, 1.0)
        );
    }
}
