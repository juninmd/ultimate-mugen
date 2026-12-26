use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{
    boss_phase_for, Event, Match, BOSS_ATTACK_FACTOR, BOSS_FINAL_SPEED, BOSS_RAGE_ATTACK,
    BOSS_SPEED_FACTOR, BOSS_STUN_TICKS,
};

fn boss_match() -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("boss", ""), 1, 0, 2);
    m.team_simul = true;
    m.start_round();
    assert!(m.enable_boss());
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

fn strike(damage: f32) -> HitDefData {
    HitDefData {
        damage,
        hitflag: "MAFD".into(),
        attr_state: "S".into(),
        ..Default::default()
    }
}

fn phase_events(m: &Match) -> Vec<u8> {
    m.events
        .iter()
        .filter_map(|e| match e {
            Event::BossPhase { phase, .. } => Some(*phase),
            _ => None,
        })
        .collect()
}

fn hit_down_to(m: &mut Match, ratio: f32) -> Vec<u8> {
    let b = m.boss_index().unwrap();
    let target = m.fighters[b].life_max * ratio;
    let damage = m.fighters[b].life - target;
    m.events.clear();
    m.apply_hit(0, b, &strike(damage), (0.0, -50.0), None);
    m.tick(&[0, 0]);
    phase_events(m)
}

#[test]
fn phases_follow_the_boss_life() {
    assert_eq!(boss_phase_for(1000.0, 1000.0), 0);
    assert_eq!(boss_phase_for(501.0, 1000.0), 0);
    assert_eq!(boss_phase_for(500.0, 1000.0), 1);
    assert_eq!(boss_phase_for(201.0, 1000.0), 1);
    assert_eq!(boss_phase_for(200.0, 1000.0), 2);
    assert_eq!(boss_phase_for(5.0, 0.0), 0);
}

#[test]
fn a_fresh_boss_starts_calm() {
    let mut m = boss_match();
    for _ in 0..120 {
        m.events.clear();
        m.tick(&[0, 0]);
        assert!(phase_events(&m).is_empty());
    }
    assert_eq!(m.boss_phase(), 0);
    assert_eq!(m.boss.unwrap().speed, BOSS_SPEED_FACTOR);
}

#[test]
fn at_half_life_the_boss_gets_enraged_and_hits_harder() {
    let mut m = boss_match();
    assert_eq!(hit_down_to(&mut m, 0.49), vec![1]);
    assert_eq!(m.boss_phase(), 1);
    let b = m.boss_index().unwrap();
    assert!((m.fighters[b].attack_mul - BOSS_ATTACK_FACTOR * BOSS_RAGE_ATTACK).abs() < 1e-4);
    assert_eq!(
        m.boss.unwrap().speed,
        BOSS_SPEED_FACTOR,
        "rage changes the attack, not the speed"
    );
    let before = m.fighters[0].life;
    m.apply_hit(b, 0, &strike(10.0), (0.0, -50.0), None);
    assert!(
        (before - m.fighters[0].life - 10.0 * BOSS_ATTACK_FACTOR * BOSS_RAGE_ATTACK).abs() < 1.0
    );
}

#[test]
fn near_the_end_the_boss_takes_its_final_form_and_moves_faster() {
    let mut m = boss_match();
    hit_down_to(&mut m, 0.49);
    assert_eq!(hit_down_to(&mut m, 0.15), vec![2]);
    assert_eq!(m.boss_phase(), 2);
    assert_eq!(m.boss.unwrap().speed, BOSS_FINAL_SPEED);
    let b = m.boss_index().unwrap();
    for _ in 0..=BOSS_STUN_TICKS {
        m.tick(&[0, 0]);
    }
    let t = m.fighters[b].state_time;
    for _ in 0..5 {
        m.tick(&[0, 0]);
    }
    assert!(
        m.fighters[b].state_time - t >= 5 * BOSS_FINAL_SPEED as i32 - 4,
        "the boss runs one more step per frame"
    );
}

#[test]
fn one_big_hit_runs_through_both_phases_in_order_and_each_fires_once() {
    let mut m = boss_match();
    assert_eq!(hit_down_to(&mut m, 0.1), vec![1, 2]);
    let b = m.boss_index().unwrap();
    assert!(
        (m.fighters[b].attack_mul - BOSS_ATTACK_FACTOR * BOSS_RAGE_ATTACK).abs() < 1e-4,
        "rage stacks once"
    );
    for _ in 0..60 {
        m.events.clear();
        m.tick(&[0, 0]);
        assert!(phase_events(&m).is_empty(), "no phase fires twice");
    }
}

#[test]
fn plain_matches_never_change_phase() {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("rival", ""), 1, 0, 2);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m.fighters[1].life = 10.0;
    m.tick(&[0, 0]);
    assert!(phase_events(&m).is_empty());
    assert_eq!(m.boss_phase(), 0);
}
