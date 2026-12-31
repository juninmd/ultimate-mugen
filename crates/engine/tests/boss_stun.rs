use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{
    boss_bars, Event, Match, BOSS_LIFE_FACTOR, BOSS_SPEED_FACTOR, BOSS_STUN_TICKS,
    ENGINE_STATE_BOSS_STUN,
};

const RESTLESS: &str = "\n[Statedef -2]\n[State -2, escape]\ntype = ChangeState\ntrigger1 = StateNo = 19904\nvalue = 0\nctrl = 1\n";

fn boss_match(boss_code: &str) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("boss", boss_code), 1, 0, 2);
    m.team_simul = true;
    m.start_round();
    assert!(m.enable_boss());
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

fn run(m: &mut Match, ticks: u32) {
    for _ in 0..ticks {
        m.tick(&[0, 0]);
    }
}

fn strike(m: &mut Match, damage: f32) {
    let hit = HitDefData {
        damage,
        hitflag: "MAFD".into(),
        attr_state: "S".into(),
        fall: true,
        kill: true,
        ground_hit_time: 20,
        ..Default::default()
    };
    let b = m.boss_index().unwrap();
    m.apply_hit(0, b, &hit, (0.0, -50.0), None);
}

fn bar(m: &Match) -> f32 {
    m.fighters[m.boss_index().unwrap()].life_max / BOSS_LIFE_FACTOR
}

fn held(m: &Match) -> bool {
    m.fighters[m.boss_index().unwrap()].state_no == ENGINE_STATE_BOSS_STUN
}

fn lose_a_bar(m: &mut Match) {
    let bar = bar(m);
    strike(m, bar);
    run(m, 1);
}

#[test]
fn the_boss_life_counts_down_in_bars() {
    assert_eq!(boss_bars(50_000.0, 50_000.0), 50);
    assert_eq!(boss_bars(49_001.0, 50_000.0), 50);
    assert_eq!(boss_bars(49_000.0, 50_000.0), 49);
    assert_eq!(boss_bars(1.0, 50_000.0), 1);
    assert_eq!(boss_bars(0.0, 50_000.0), 0);
}

#[test]
fn losing_a_bar_stuns_the_boss_for_three_seconds_and_then_it_fights_again() {
    let mut m = boss_match("");
    let b = m.boss_index().unwrap();
    lose_a_bar(&mut m);
    assert!(m.events.iter().any(|e| matches!(e, Event::BossStun { .. })));
    for tick in 0..BOSS_STUN_TICKS {
        assert!(held(&m), "still stunned after {tick} ticks");
        assert!(!m.fighters[b].ctrl);
        run(&mut m, 1);
    }
    assert!(!held(&m));
    assert!(m.fighters[b].ctrl && m.fighters[b].move_type != 'H');
    let t = m.fighters[b].state_time;
    run(&mut m, 10);
    assert_eq!(
        m.fighters[b].state_time - t,
        10 * BOSS_SPEED_FACTOR as i32,
        "back to double speed"
    );
}

#[test]
fn damage_inside_a_bar_does_not_stun() {
    let mut m = boss_match("");
    let part = bar(&m) * 0.3;
    for _ in 0..3 {
        strike(&mut m, part);
        run(&mut m, 1);
        assert!(!held(&m));
    }
    strike(&mut m, part);
    run(&mut m, 1);
    assert!(held(&m), "the fourth hit empties the bar");
}

#[test]
fn another_bar_lost_during_the_stun_starts_the_three_seconds_again() {
    let mut m = boss_match("");
    for _ in 0..5 {
        lose_a_bar(&mut m);
        run(&mut m, BOSS_STUN_TICKS - 20);
        assert!(held(&m), "no rescue breaks a long stun");
    }
    let b = m.boss_index().unwrap();
    assert_eq!(m.fighters[b].ikemen.rescued, 0);
    run(&mut m, 21);
    assert!(!held(&m));
}

#[test]
fn hits_on_a_stunned_boss_take_life_without_knocking_it_down() {
    let mut m = boss_match("");
    let b = m.boss_index().unwrap();
    lose_a_bar(&mut m);
    let before = m.fighters[b].life;
    strike(&mut m, 80.0);
    run(&mut m, 5);
    assert_eq!(m.fighters[b].life, before - 80.0);
    assert!(held(&m) && !m.fighters[b].ghv.fall);
}

#[test]
fn the_boss_own_code_cannot_leave_the_stun_early() {
    let mut m = boss_match(RESTLESS);
    lose_a_bar(&mut m);
    run(&mut m, 60);
    assert!(held(&m));
}

#[test]
fn a_stun_drops_the_attack_and_brings_a_flying_boss_down() {
    let mut m = boss_match("");
    let b = m.boss_index().unwrap();
    let f = &mut m.fighters[b];
    (f.pos.y, f.vel.y, f.state_type, f.move_type, f.hitdef_active) = (-90.0, -6.0, 'A', 'A', true);
    lose_a_bar(&mut m);
    assert!(held(&m) && !m.fighters[b].hitdef_active);
    run(&mut m, 90);
    let f = &m.fighters[b];
    assert_eq!(f.pos.y, f.ground_level);
}

#[test]
fn a_stunned_boss_can_still_be_knocked_out() {
    let mut m = boss_match("");
    let b = m.boss_index().unwrap();
    lose_a_bar(&mut m);
    m.fighters[b].life = 50.0;
    strike(&mut m, 80.0);
    run(&mut m, 240);
    assert!(!m.boss.unwrap().stunned());
    assert!(m.round_state >= 3);
    assert_eq!(m.winner_side, 0);
}

#[test]
fn the_stun_ends_with_the_round() {
    let mut m = boss_match("");
    lose_a_bar(&mut m);
    m.fighters[0].life = 0.0;
    m.fighters[0].alive = false;
    run(&mut m, 30);
    assert!(m.round_state > 2);
    assert!(!held(&m));
}
