use super::*;
use super::*;

fn sample(bits: u32) -> Sample {
    Sample {
        bits,
        facing: 1.0,
        form: 0,
        power: 3000.0,
    }
}

fn hold(t: &mut Tracker, bits: u32, frames: usize) -> bool {
    (0..frames).any(|_| t.observe(sample(bits), 1.0))
}

#[test]
fn lessons_advance_in_order_and_finish() {
    let mut t = Tracker::new();
    assert!(hold(&mut t, k::R, 20));
    assert!(hold(&mut t, k::L, 30));
    assert!(t.observe(sample(0), 1.0) == false);
    assert!(t.observe(sample(k::X), 1.0));
    assert!(t.observe(sample(0), 1.0) == false);
    assert!(t.observe(sample(k::D2), 1.0));
    assert!(hold(&mut t, k::S, 45));
    assert!(!t.observe(sample(0), 1.0));
    let mut transformed = sample(0);
    transformed.form = 1;
    assert!(t.observe(transformed, 1.0));
    let mut super_sample = sample(k::D2 | k::W);
    super_sample.form = 1;
    assert!(t.observe(super_sample, 1.0));
    assert!(t.done());
    assert!(!t.observe(sample(k::X), 1.0));
}

#[test]
fn holding_lessons_reset_when_released() {
    let mut t = Tracker::new();
    assert!(!hold(&mut t, k::R, 19));
    assert!(!t.observe(sample(0), 1.0));
    assert_eq!(t.progress(), 0.0);
    assert!(!hold(&mut t, k::R, 19));
    assert!(t.observe(sample(k::R), 1.0));
}

#[test]
fn block_is_relative_to_facing() {
    let mut t = Tracker {
        lesson: 1,
        ..Tracker::default()
    };
    let mut wrong = sample(k::L);
    wrong.facing = -1.0;
    assert!(!(0..40).any(|_| t.observe(wrong, 1.0)));
    let mut back = sample(k::R);
    back.facing = -1.0;
    assert!((0..30).any(|_| t.observe(back, 1.0)));
}

#[test]
fn attack_needs_a_fresh_press_not_a_hold() {
    let mut t = Tracker {
        lesson: 2,
        prev: k::X,
        ..Tracker::default()
    };
    assert!(!t.observe(sample(k::X), 1.0));
    assert!(!t.observe(sample(0), 1.0));
    assert!(t.observe(sample(k::A), 1.0));
}

#[test]
fn super_also_counts_meter_spent() {
    let mut t = Tracker {
        lesson: 6,
        prev_power: 3000.0,
        ..Tracker::default()
    };
    let mut spent = sample(0);
    spent.power = 2000.0;
    assert!(t.observe(spent, 1.0));
    assert!(t.done());
}

#[test]
fn notation_shows_direction_and_buttons() {
    assert_eq!(notation(0), "·");
    assert_eq!(notation(k::D | k::R | k::X), "↘ LP");
    assert_eq!(notation(k::L | k::D2 | k::W), "← SP1+SP2");
}
