use crate::support;
use support::*;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

fn two_v_two(arena: bool) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    for side in [0, 1, 0, 1] {
        m.add_player(mugen_char("member", ""), side, 0, 1 + side as i32);
    }
    m.team_simul = true;
    m.team_size = [2, 2];
    m.set_zoom_for_teams(2, 0.5);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0; 4]);
    }
    if arena {
        m.enable_power_arena();
    }
    m
}

fn spread(m: &mut Match, pilot_x: f32, crowd_x: f32) {
    m.fighters[0].pos.x = pilot_x;
    for i in 1..4 {
        m.fighters[i].pos.x = crowd_x + i as f32 * 4.0;
    }
}

fn pilot_on_screen(m: &Match) -> bool {
    let x = m.fighters[0].pos.x;
    let half = m.view_w / 2.0;
    x > m.camera.x - half && x < m.camera.x + half
}

#[test]
fn the_camera_keeps_the_human_framed_when_the_team_scatters_in_the_arena() {
    let mut m = two_v_two(true);
    m.zoom_max = 1.2;
    for _ in 0..60 {
        spread(&mut m, -520.0, 520.0);
        m.tick(&[k::PILOT, 0, 0, 0]);
    }
    assert!(m.fighters[0].piloted);
    assert!(!m.fighters[1].piloted);
    assert!(
        pilot_on_screen(&m),
        "pilot at {} outside view centred on {} (w {})",
        m.fighters[0].pos.x,
        m.camera.x,
        m.view_w
    );
}

#[test]
fn without_a_human_pilot_the_arena_camera_keeps_framing_the_crowd() {
    let mut m = two_v_two(true);
    m.zoom_max = 1.2;
    for _ in 0..60 {
        spread(&mut m, -520.0, 520.0);
        m.tick(&[0; 4]);
    }
    assert!(!m.fighters[0].piloted);
    assert!(
        !pilot_on_screen(&m),
        "the crowd wins when nobody is a human pilot"
    );
}

#[test]
fn the_pilot_bit_never_reaches_the_fighter_command_buffer() {
    let mut m = two_v_two(false);
    m.tick(&[k::PILOT, 0, 0, 0]);
    assert!(m.fighters[0].piloted);
    let h = &m.fighters[0].history;
    assert_eq!(h.at(h.tick) & k::PILOT, 0);
}
