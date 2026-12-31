use crate::lane_depth::{arena, JAB_STATE};
use crate::support;
use support::*;
use ume_engine::input::k;

#[test]
fn one_tap_takes_a_whole_step_up_and_holding_keeps_walking() {
    let mut m = arena(true);
    m.tick(&[k::LANE_UP, 0]);
    ticks(&mut m, 20);
    let step = -m.fighters[0].lane;
    assert!(
        (step - ume_engine::lane::STEP).abs() < 0.01,
        "a tap moved {step}"
    );
    for _ in 0..12 {
        m.tick(&[k::LANE_UP, 0]);
    }
    assert!(
        -m.fighters[0].lane > step * 2.5,
        "holding goes on past one step"
    );
}

#[test]
fn walking_the_street_neither_jumps_nor_crouches() {
    let mut m = arena(true);
    for held in [k::LANE_UP | k::U, k::LANE_DOWN | k::D] {
        for _ in 0..12 {
            m.tick(&[held | k::MOTION, 0]);
            assert!(m.fighters[0].state_type == 'S' && m.fighters[0].pos.y == 0.0);
        }
    }
    for _ in 0..20 {
        m.tick(&[k::LANE_UP | k::U | k::MOTION, 0]);
        assert!(!m.fighters[0].super_jumping(), "down then up only walks");
    }
    m.tick(&[k::JUMP | k::MOTION, 0]);
    ticks(&mut m, 8);
    assert!(m.fighters[0].pos.y < 0.0, "the jump button jumps");
}

#[test]
fn a_hop_crosses_the_street_and_cannot_be_hit() {
    let mut m = arena(true);
    face_off(&mut m, 30.0);
    let start = m.fighters[0].life;
    enter(&mut m, 1, JAB_STATE);
    m.tick(&[k::DODGE | k::LANE_UP, 0]);
    ticks(&mut m, 30);
    assert!(
        m.fighters[0].lane <= -25.0,
        "ended at {}",
        m.fighters[0].lane
    );
    assert_eq!(m.fighters[0].life, start);
}

#[test]
fn a_shot_flies_in_the_lane_it_was_fired_from() {
    let shot_damage = |lane: f32| {
        let mut m = arena(true);
        face_off(&mut m, 120.0);
        m.fighters[0].power = 3000.0;
        m.fighters[1].lane = lane;
        let start = m.fighters[1].life;
        for bits in [k::D, k::D | k::R, k::R, k::R | k::X] {
            for _ in 0..3 {
                m.tick(&[bits | k::MOTION, 0]);
            }
        }
        let mut fired = false;
        for _ in 0..120 {
            m.tick(&[0, 0]);
            fired |= !m.projectiles.is_empty();
        }
        assert!(fired, "the motion fires while walking the street");
        start - m.fighters[1].life
    };
    assert!(shot_damage(0.0) > 0.0);
    assert_eq!(shot_damage(38.0), 0.0);
}
