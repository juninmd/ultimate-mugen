use super::*;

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
fn chained_seek_uses_pending_target_instead_of_intermediate_tick() {
    assert_eq!(chained_seek_target(30, None, SEEK_TICKS, 420), 90);
    assert_eq!(chained_seek_target(12, Some(120), -SEEK_TICKS, 420), 60);
    assert_eq!(chained_seek_target(12, Some(120), SEEK_TICKS, 420), 180);
    assert_eq!(chained_seek_target(0, Some(420), SEEK_TICKS, 420), 420);
    assert_eq!(chained_seek_target(12, Some(30), -SEEK_TICKS, 420), 0);
}

#[test]
fn pending_seek_target_and_clear_reset_state() {
    use crate::app::replay_seek;
    replay_seek::clear();
    assert!(!replay_seek::is_seeking());
    assert_eq!(replay_seek::pending_target(), None);
    replay_seek::request(120);
    assert!(replay_seek::is_seeking());
    assert_eq!(replay_seek::pending_target(), Some(120));
    replay_seek::clear();
    assert!(!replay_seek::is_seeking());
    assert_eq!(replay_seek::pending_target(), None);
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
