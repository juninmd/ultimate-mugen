use super::input::key_control;
use super::*;

fn overlaps(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

#[test]
fn buttons_are_tall_ordered_and_do_not_overlap() {
    let rects = button_rects();
    for (i, (_, rect)) in rects.iter().enumerate() {
        assert!(rect.3 >= 36.0, "button {i} is too short");
        assert!(rect.0 >= BAR.0 && rect.1 >= BAR.1);
        assert!(rect.0 + rect.2 <= BAR.0 + BAR.2);
        assert!(rect.1 + rect.3 <= BAR.1 + BAR.3);
        for (_, other) in rects.iter().skip(i + 1) {
            assert!(!overlaps(*rect, *other), "buttons overlap");
        }
    }
    let timeline = timeline_rect();
    for (_, rect) in rects {
        assert!(!overlaps(timeline, rect));
    }
}

#[test]
fn hit_maps_button_centers_edges_and_outside() {
    for (control, (x, y, w, h)) in button_rects() {
        assert_eq!(Control::hit(x + w / 2.0, y + h / 2.0), Some(control));
        assert_eq!(Control::hit(x + 0.5, y + 0.5), Some(control));
        assert_eq!(Control::hit(x + w - 0.5, y + h - 0.5), Some(control));
        assert_eq!(Control::hit(x - 0.5, y + h / 2.0), None);
        assert_eq!(Control::hit(x + w / 2.0, y - 0.5), None);
        assert_eq!(Control::hit(x + w / 2.0, y + h + 0.5), None);
    }
    assert_eq!(Control::hit(0.0, 0.0), None);
    assert_eq!(Control::hit(VW, VH), None);
}

#[test]
fn ended_buttons_stay_tall_and_clickable() {
    let (ex, ey, ew, eh) = ENDED;
    for (control, (x, y, w, h)) in ended_buttons() {
        assert!(h >= 36.0);
        assert!(x >= ex && y >= ey && x + w <= ex + ew && y + h <= ey + eh);
        assert_eq!(ended_hit(x + w / 2.0, y + h / 2.0), Some(control));
    }
    assert_eq!(ended_hit(ex + 4.0, ey + 4.0), None);
}

#[test]
fn fraction_and_tick_at_clamp_empty_ends_and_huge_totals() {
    assert_eq!(fraction(0, 0), 0.0);
    assert_eq!(fraction(5, 0), 0.0);
    assert_eq!(fraction(0, 10), 0.0);
    assert_eq!(fraction(5, 10), 0.5);
    assert_eq!(fraction(10, 10), 1.0);
    assert_eq!(fraction(50, 10), 1.0);
    assert_eq!(fraction(usize::MAX, usize::MAX), 1.0);
    assert_eq!(tick_at(0.5, 0), 0);
    assert_eq!(tick_at(0.0, 10), 0);
    assert_eq!(tick_at(0.5, 10), 5);
    assert_eq!(tick_at(1.0, 10), 10);
    assert_eq!(tick_at(-3.0, 10), 0);
    assert_eq!(tick_at(9.0, 10), 10);
    assert_eq!(tick_at(f32::NAN, 10), 0);
    assert_eq!(tick_at(f32::INFINITY, 10), 10);
    assert_eq!(tick_at(1.0, usize::MAX), usize::MAX);
    assert!(tick_at(0.5, usize::MAX) <= usize::MAX);
}

#[test]
fn ended_only_reports_the_final_and_later_frames() {
    assert!(!ended(0, 0));
    assert!(!ended(10, 0));
    assert!(!ended(0, 10));
    assert!(!ended(9, 10));
    assert!(ended(10, 10));
    assert!(ended(11, 10));
}

#[test]
fn seek_target_clamps_at_both_ends() {
    assert_eq!(seek_target(30, -SEEK_TICKS, 420), 0);
    assert_eq!(seek_target(30, SEEK_TICKS, 420), 90);
    assert_eq!(seek_target(400, SEEK_TICKS, 420), 420);
    assert_eq!(seek_target(420, SEEK_TICKS, 420), 420);
    assert_eq!(seek_target(0, -SEEK_TICKS, 420), 0);
    assert_eq!(seek_target(10, 60, 0), 0);
}

#[test]
fn seek_budget_is_capped_converges_without_overshoot_and_rewinds() {
    use crate::app::replay_seek::{needs_rebuild, steps, MAX_TICKS_PER_FRAME};
    assert_eq!(steps(0, 100), MAX_TICKS_PER_FRAME);
    assert_eq!(steps(95, 100), 5);
    assert_eq!(steps(100, 100), 0);
    assert_eq!(steps(120, 100), 0);
    let mut tick = 0;
    let mut frames = 0;
    while tick < 100 {
        tick += steps(tick, 100);
        frames += 1;
        assert!(frames < 100, "seek did not converge");
    }
    assert_eq!(tick, 100, "seek overshot its target");
    assert!(needs_rebuild(180, 120));
    assert!(!needs_rebuild(120, 120));
    assert!(!needs_rebuild(0, 120));
}

#[test]
fn key_mapping_toggles_pauses_steps_speeds_and_leaves() {
    let none = Keys::default();
    assert_eq!(key_control(false, false, none), None);
    assert_eq!(
        key_control(
            false,
            false,
            Keys {
                pause: true,
                ..none
            }
        ),
        Some(Control::Pause)
    );
    assert_eq!(
        key_control(
            true,
            false,
            Keys {
                pause: true,
                ..none
            }
        ),
        Some(Control::Resume)
    );
    assert_eq!(
        key_control(
            false,
            true,
            Keys {
                pause: true,
                ..none
            }
        ),
        None
    );
    assert_eq!(
        key_control(true, false, Keys { step: true, ..none }),
        Some(Control::Step)
    );
    assert_eq!(key_control(false, false, Keys { step: true, ..none }), None);
    assert_eq!(key_control(true, true, Keys { step: true, ..none }), None);
    assert_eq!(
        key_control(
            false,
            false,
            Keys {
                speed1: true,
                ..none
            }
        ),
        Some(Control::Speed(1.0))
    );
    assert_eq!(
        key_control(
            false,
            false,
            Keys {
                speed2: true,
                ..none
            }
        ),
        Some(Control::Speed(2.0))
    );
    assert_eq!(
        key_control(
            false,
            false,
            Keys {
                speed4: true,
                ..none
            }
        ),
        Some(Control::Speed(4.0))
    );
    assert_eq!(
        key_control(
            false,
            true,
            Keys {
                restart: true,
                pause: true,
                ..none
            }
        ),
        Some(Control::Restart)
    );
    assert_eq!(
        key_control(
            false,
            true,
            Keys {
                back: true,
                restart: true,
                ..none
            }
        ),
        Some(Control::Exit)
    );
    assert_eq!(
        key_control(false, false, Keys { seek_fwd: true, ..none }),
        Some(Control::Seek(SEEK_TICKS))
    );
    assert_eq!(
        key_control(true, false, Keys { seek_back: true, ..none }),
        Some(Control::Seek(-SEEK_TICKS))
    );
    assert_eq!(
        key_control(true, true, Keys { seek_back: true, ..none }),
        Some(Control::Seek(-SEEK_TICKS))
    );
    assert_eq!(
        key_control(
            false,
            false,
            Keys {
                seek_back: true,
                seek_fwd: true,
                ..none
            }
        ),
        None
    );
    assert_eq!(
        key_control(
            false,
            false,
            Keys {
                step: true,
                seek_fwd: true,
                ..none
            }
        ),
        Some(Control::Seek(SEEK_TICKS))
    );
}
