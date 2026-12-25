use super::framing::{center_above, keep_inside, Figure};
use super::{curtain, frame, Phase, Rig};
use ume_engine::matchs::Match;

const STEP: f32 = 1.0 / 60.0;

fn duel(p1: f32, p2: f32) -> Match {
    let mut m = Match::new(
        ume_engine::common::common_def(),
        None,
        ume_engine::common::flat_stage(),
    );
    m.add_player(ume_engine::common::common_def(), 0, 0, 1);
    m.add_player(ume_engine::common::common_def(), 1, 0, 2);
    m.fighters[0].pos.x = p1;
    m.fighters[1].pos.x = p2;
    m
}

fn knocked_out(m: &mut Match, winner: i32) {
    m.round_state = 3;
    m.won_by_ko = true;
    m.winner_side = winner;
    m.wins = [0, 0];
    m.wins[winner as usize] = 1;
}

fn play(rig: &mut Rig, m: &mut Match, from: i32, ticks: i32, mut each: impl FnMut(&Rig)) {
    for tick in from..from + ticks {
        m.round_time = tick;
        rig.retarget(m);
        rig.ease(STEP);
        each(rig);
    }
}

fn winner_on_screen(rig: &mut Rig, m: &mut Match, x: f32) -> (f32, f32) {
    let zoom = 1.0 + rig.zoom(1.0);
    let resting = rig.travel(m, 1.0);
    let center = rig.center(m, zoom, (m.view_w * 0.5, m.view_h * 0.5), 1.0);
    let seen = |at: f32, center: f32, size: f32| 0.5 + (at - center) * zoom / size;
    let feet = m.stage.zoffset - m.camera.y;
    let spot = (
        seen(x - m.camera.x + m.view_w * 0.5, center.0, m.view_w),
        seen(feet, center.1, m.view_h),
    );
    m.camera.x = resting;
    spot
}

#[test]
fn the_winner_ends_up_centred_with_the_feet_in_view_wherever_the_knockout_happened() {
    let edge = duel(0.0, 0.0).stage.bound_left;
    for x in [0.0, 90.0, edge - 150.0] {
        let mut m = duel(x, x + 60.0);
        m.camera.x = x.max(edge);
        let mut rig = Rig::default();
        rig.retarget(&m);
        knocked_out(&mut m, 0);
        play(&mut rig, &mut m, 0, 100, |_| {});
        m.round_state = 4;
        play(&mut rig, &mut m, 0, 150, |_| {});
        let (across, down) = winner_on_screen(&mut rig, &mut m, x);
        assert!(
            (0.2..=0.65).contains(&across),
            "winner at {x} drawn at {across} of the width"
        );
        assert!(
            (0.8..0.97).contains(&down),
            "feet drawn at {down} of the height"
        );
        if x >= edge {
            assert!(
                (across - 0.5).abs() < 0.05,
                "nothing stops the camera at {x}, yet it shows {across}"
            );
        }
    }
}

#[test]
fn the_camera_never_falls_back_to_neutral_between_the_knockout_and_the_win_pose() {
    let mut m = duel(-30.0, 30.0);
    let mut rig = Rig::default();
    rig.retarget(&m);
    knocked_out(&mut m, 0);
    play(&mut rig, &mut m, 0, 40, |_| {});
    let mut lowest = f32::MAX;
    let mut previous = rig.zoom(1.0);
    let mut jump = 0.0f32;
    let mut watch = |rig: &Rig| {
        let zoom = rig.zoom(1.0);
        lowest = lowest.min(zoom);
        jump = jump.max((zoom - previous).abs());
        previous = zoom;
    };
    play(&mut rig, &mut m, 40, 260, &mut watch);
    m.round_state = 4;
    play(&mut rig, &mut m, 0, 170, &mut watch);
    assert!(lowest > 0.3, "the zoom dropped to {lowest}");
    assert!(jump < 0.03, "the zoom jumped by {jump} in one frame");
}

#[test]
fn later_rounds_open_with_a_push_that_is_over_before_the_fight() {
    let mut m = duel(-70.0, 70.0);
    m.round_no = 2;
    let opening = frame(&m).expect("round 2 has an opening shot");
    assert_eq!(opening.phase, Phase::Round);
    assert!(opening.sample.zoom > 0.1);
    m.round_state = 1;
    m.round_time = 60;
    let last = frame(&m).unwrap().sample;
    assert!(last.zoom < 0.01 && last.focus < 0.02, "{last:?}");
    m.round_state = 2;
    assert!(frame(&m).is_none(), "play is never framed");
}

#[test]
fn a_time_over_or_a_draw_has_no_knockout_shot() {
    let mut m = duel(-30.0, 30.0);
    knocked_out(&mut m, 0);
    m.won_by_ko = false;
    assert!(frame(&m).is_none());
    m.won_by_ko = true;
    m.winner_side = -2;
    assert!(frame(&m).is_none());
}

#[test]
fn a_crowded_fight_keeps_the_play_camera() {
    let mut m = duel(-30.0, 30.0);
    m.add_player(ume_engine::common::common_def(), 0, 0, 3);
    knocked_out(&mut m, 0);
    let mut rig = Rig::default();
    play(&mut rig, &mut m, 0, 120, |_| {});
    assert_eq!(rig.zoom(1.0), 0.0);
    assert_eq!(rig.focus((3.0, 4.0), 1.0), (3.0, 4.0));
}

#[test]
fn reduce_motion_leaves_the_camera_where_it_was() {
    let mut m = duel(-300.0, -240.0);
    knocked_out(&mut m, 0);
    let mut rig = Rig::default();
    play(&mut rig, &mut m, 0, 100, |_| {});
    let before = m.camera.x;
    assert_eq!(rig.travel(&mut m, 0.0), before);
    assert_eq!(m.camera.x, before);
    assert_eq!(
        rig.center(&m, 1.0, (10.0, 20.0), 0.0),
        (m.view_w * 0.5, m.view_h * 0.5)
    );
}

#[test]
fn a_taller_fighter_gets_a_wider_shot_and_the_window_stays_inside_the_view() {
    let view = (426.0, 240.0);
    let figure = |height: f32, span: f32| Figure {
        height,
        span,
        ..Default::default()
    };
    assert!(figure(170.0, 0.0).closest_zoom(view) < figure(100.0, 0.0).closest_zoom(view));
    assert!(figure(100.0, 300.0).closest_zoom(view) < figure(100.0, 40.0).closest_zoom(view));
    assert_eq!(
        figure(900.0, 900.0).closest_zoom(view),
        1.0,
        "a giant is never zoomed out of the stage"
    );
    for zoom in [1.0, 1.4, 2.0] {
        let center = keep_inside(-500.0, view.0, zoom);
        assert!((center - view.0 * 0.5 / zoom).abs() < 1e-3);
        assert!(center_above(205.0, view.1, zoom) < 205.0);
    }
}

#[test]
fn the_curtain_closes_only_when_another_round_follows() {
    let mut m = duel(-30.0, 30.0);
    knocked_out(&mut m, 0);
    m.round_state = 4;
    m.round_time = 100;
    assert_eq!(curtain(&m), 0.0);
    m.round_time = 170;
    assert_eq!(curtain(&m), 1.0);
    m.wins[0] = m.rounds_to_win;
    assert_eq!(curtain(&m), 0.0, "the match end keeps the winner in view");
    m.round_state = 0;
    m.round_no = 2;
    m.round_time = 0;
    assert_eq!(curtain(&m), 1.0);
    m.round_time = 20;
    assert_eq!(curtain(&m), 0.0);
}
