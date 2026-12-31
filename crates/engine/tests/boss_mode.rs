use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{
    Match, ARENA_HALF_WIDTH, BOSS_ATTACK_FACTOR, BOSS_LIFE_FACTOR, BOSS_MIN_TILES, BOSS_SQUAD_MAX,
    ENGINE_STATE_ARENA_EXIT,
};

fn boss_match(squad: usize) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("boss", ""), 1, 0, 2);
    for k in 1..squad {
        m.add_player(mugen_char(&format!("ally{k}"), ""), 0, 0, 1);
    }
    m.team_simul = true;
    m.start_round();
    assert!(m.enable_boss());
    run(&mut m, squad + 1, 1);
    while m.round_state != 2 {
        run(&mut m, squad + 1, 1);
    }
    m
}

fn run(m: &mut Match, players: usize, n: usize) {
    for _ in 0..n {
        m.tick(&vec![0; players]);
    }
}

fn strike(damage: f32) -> HitDefData {
    HitDefData {
        damage,
        hitflag: "MAFD".into(),
        attr_state: "S".into(),
        fall: true,
        kill: true,
        ground_hit_time: 20,
        ..Default::default()
    }
}

fn boss(m: &Match) -> usize {
    m.boss_index().expect("boss present")
}

#[test]
fn the_boss_gets_fifty_times_the_life_ten_times_the_attack_and_a_full_meter() {
    let plain = {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(mugen_char("boss", ""), 1, 0, 2);
        m.fighters[0].life_max
    };
    let m = boss_match(3);
    let b = &m.fighters[boss(&m)];
    assert_eq!(b.side, 1);
    assert_eq!((BOSS_LIFE_FACTOR, BOSS_ATTACK_FACTOR), (50.0, 10.0));
    assert_eq!(b.life_max, plain * BOSS_LIFE_FACTOR);
    assert_eq!(b.life, b.life_max);
    assert_eq!(b.attack_mul, BOSS_ATTACK_FACTOR);
    assert_eq!(b.power, b.power_max);
}

#[test]
fn hits_on_the_boss_take_life_but_never_stun_or_knock_it_down() {
    let mut m = boss_match(2);
    let b = boss(&m);
    let before = m.fighters[b].life;
    let state = m.fighters[b].state_no;
    m.apply_hit(0, b, &strike(80.0), (0.0, -50.0), None);
    let f = &m.fighters[b];
    assert_eq!(f.life, before - 80.0);
    assert_eq!(f.state_no, state, "the boss keeps doing what it was doing");
    assert_ne!(f.move_type, 'H');
    assert!(!f.ghv.fall);
    assert_eq!(f.hit_shake, 0, "no hit freeze on the boss");
    assert_eq!(
        m.fighters[0].move_hit, 1,
        "the attacker still registers the hit"
    );
}

#[test]
fn the_boss_hits_ten_times_harder() {
    let mut m = boss_match(2);
    let b = boss(&m);
    let before = m.fighters[0].life;
    m.apply_hit(b, 0, &strike(10.0), (0.0, -50.0), None);
    assert_eq!(before - m.fighters[0].life, 10.0 * BOSS_ATTACK_FACTOR);
}

#[test]
fn a_lethal_hit_knocks_the_boss_out_and_the_squad_wins() {
    let mut m = boss_match(3);
    let b = boss(&m);
    m.fighters[b].life = 50.0;
    m.apply_hit(0, b, &strike(80.0), (0.0, -50.0), None);
    assert_eq!(m.fighters[b].life, 0.0);
    run(&mut m, 4, 240);
    assert!(m.round_state >= 3);
    assert_eq!(m.winner_side, 0);
}

#[test]
fn the_boss_moves_twice_as_fast_and_keeps_its_meter_full() {
    let mut m = boss_match(2);
    let b = boss(&m);
    m.fighters[b].power = 0.0;
    let (hero_t, boss_t) = (m.fighters[0].state_time, m.fighters[b].state_time);
    run(&mut m, 3, 10);
    assert_eq!(m.fighters[0].state_time - hero_t, 10);
    assert_eq!(m.fighters[b].state_time - boss_t, 20);
    assert_eq!(m.fighters[b].power, m.fighters[b].power_max);
}

#[test]
fn twenty_fighters_face_the_boss_on_a_wide_map_with_the_squad_on_the_left() {
    let mut m = boss_match(BOSS_SQUAD_MAX);
    assert!(m.arena_half >= ARENA_HALF_WIDTH * BOSS_MIN_TILES as f32);
    let b = boss(&m);
    let boss_x = m.fighters[b].pos.x;
    assert!(m
        .roots()
        .filter(|f| f.side == 0)
        .all(|f| f.pos.x < boss_x && f.pos.x > -m.arena_half));
    run(&mut m, BOSS_SQUAD_MAX + 1, 600);
    assert_eq!(m.round_state, 2);
    assert_eq!(m.roots().count(), BOSS_SQUAD_MAX + 1);
}

#[test]
fn the_boss_cannot_run_off_the_map_but_a_squad_fighter_can() {
    let mut m = boss_match(2);
    let b = boss(&m);
    let half = m.arena_half;
    for (i, x) in [(b, half + 30.0), (0, -half - 30.0)] {
        m.fighters[i].pos.x = x;
        m.fighters[i].pos.y = 8.0;
    }
    run(&mut m, 3, 5);
    let f = &m.fighters[b];
    assert!(
        f.alive && f.pos.x.abs() < half,
        "the boss stays on the map, got x = {}",
        f.pos.x
    );
    assert_ne!(f.state_no, ENGINE_STATE_ARENA_EXIT);
    assert_eq!(m.fighters[0].state_no, ENGINE_STATE_ARENA_EXIT);
    assert_eq!(m.round_state, 2);
}
