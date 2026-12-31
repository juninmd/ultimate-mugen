use super::*;
use super::*;

#[test]
fn input_buffer_coalesces_and_caps() {
    let mut entries = Vec::new();
    push_input(&mut entries, k::R, 3);
    push_input(&mut entries, k::R, 3);
    push_input(&mut entries, k::X, 3);
    push_input(&mut entries, k::A, 3);
    push_input(&mut entries, k::B, 3);
    assert_eq!(entries, vec![(k::X, 1), (k::A, 1), (k::B, 1)]);
}

#[test]
fn input_history_only_shows_when_enabled_with_entries() {
    assert!(history_visible(true, 1));
    assert!(!history_visible(false, 5));
    assert!(!history_visible(true, 0));
}

#[test]
fn notation_is_facing_relative_numpad() {
    assert_eq!(notation(0, 1.0), "5");
    assert_eq!(notation(k::D | k::R | k::X, 1.0), "3LP");
    assert_eq!(notation(k::D | k::R | k::X, -1.0), "1LP");
    assert_eq!(notation(k::L, -1.0), "6");
    assert_eq!(notation(k::D2 | k::W, 1.0), "5SP1+SP2");
}

#[test]
fn analyze_matches_devtools_convention() {
    let frames = [(3, false), (2, true), (4, false)];
    assert_eq!(analyze(&frames), (4, 2, 4, 9));
    assert_eq!(analyze(&[(5, false)]), (0, 0, 0, 5));
    assert_eq!(analyze(&[(-1, true), (2, false)]), (1, 1, 2, 3));
}

#[test]
fn anim_frame_data_reads_hitboxes_from_the_animation() {
    let mk = |time, hit| ume_engine::chardef::AnimFrame {
        group: 0,
        index: 0,
        x: 0.0,
        y: 0.0,
        time,
        flip_h: false,
        flip_v: false,
        blend: ume_engine::chardef::Blend::None,
        alpha: None,
        xscale: 1.0,
        yscale: 1.0,
        angle: 0.0,
        clsn1: if hit {
            vec![[0.0, 0.0, 1.0, 1.0]]
        } else {
            vec![]
        },
        clsn2: vec![],
        interp: None,
    };
    let anim = ume_engine::chardef::Animation {
        id: 210,
        frames: vec![mk(2, false), mk(3, true), mk(4, false)],
        loop_start: 0,
        total_time: 9,
    };
    let fd = anim_frame_data(&anim);
    assert_eq!(
        (fd.anim, fd.startup, fd.active, fd.recovery, fd.total),
        (210, 3, 3, 4, 9)
    );
}

#[test]
fn tracker_keeps_last_move_and_ignores_recovery_anim() {
    let mut tracker = MoveTracker::default();
    let hit = FrameData {
        state: 200,
        anim: 200,
        startup: 4,
        active: 2,
        recovery: 8,
        total: 13,
    };
    tracker.observe_data(Some(hit));
    tracker.observe_data(Some(FrameData {
        anim: 201,
        startup: 0,
        active: 0,
        ..hit
    }));
    assert_eq!(tracker.last, Some(hit));
    let next = FrameData {
        state: 210,
        anim: 210,
        ..hit
    };
    tracker.observe_data(Some(next));
    assert_eq!(tracker.last, Some(next));
}
