use crate::support;

use support::{duel, mugen_char, ticks};
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{Match, ARENA_HALF_WIDTH, ENGINE_STATE_ARENA_EXIT};

fn hit(damage: f32) -> HitDefData {
    HitDefData {
        attr_state: "S".into(),
        hitflag: "MAFD".into(),
        guardflag: "".into(),
        damage,
        guard_damage: 0.0,
        ground_vel: [-4.0, 0.0],
        air_vel: [-4.0, -3.0],
        ground_hit_time: 12,
        kill: true,
        p1stateno: -1,
        p2stateno: -1,
        ..Default::default()
    }
}

fn arena(ring_out: bool) -> Match {
    let fighter = mugen_char("arena fighter", "");
    let mut battle = duel(fighter.clone(), fighter);
    battle.enable_power_arena();
    if ring_out {
        battle.enable_ring_out();
    }
    battle
}

#[test]
fn ring_out_needs_the_power_arena() {
    let fighter = mugen_char("arena fighter", "");
    let mut battle = duel(fighter.clone(), fighter);
    battle.enable_ring_out();
    assert!(!battle.ring_out);
}

#[test]
fn a_lethal_hit_leaves_one_life_and_no_knockout() {
    let mut battle = arena(true);
    battle.apply_hit(0, 1, &hit(5000.0), (0.0, 0.0), None);
    ticks(&mut battle, 30);
    let defender = &battle.fighters[1];
    assert!(defender.alive);
    assert!(defender.life >= 1.0);
    assert_eq!(battle.winner_side, -1);
    assert_eq!(battle.round_state, 2);
}

#[test]
fn the_same_hit_launches_farther_at_low_life() {
    let launch = |life: f32| {
        let mut battle = arena(true);
        battle.fighters[1].life = life;
        battle.apply_hit(0, 1, &hit(1.0), (0.0, 0.0), None);
        let g = &battle.fighters[1].ghv;
        (g.xvel.abs(), g.yvel, g.fall)
    };
    let (full, full_y, full_fall) = launch(1000.0);
    let (low, low_y, low_fall) = launch(100.0);
    assert!(low > full * 1.8, "{low} vs {full}");
    assert!(!full_fall && full_y == 0.0);
    assert!(low_fall && low_y < 0.0);
}

#[test]
fn life_rules_still_knock_out() {
    let mut battle = arena(false);
    battle.apply_hit(0, 1, &hit(5000.0), (0.0, 0.0), None);
    assert!(!battle.fighters[1].alive);
}

#[test]
fn falling_off_the_arena_still_eliminates() {
    let mut battle = arena(true);
    let player = &mut battle.fighters[0];
    player.pos.x = -ARENA_HALF_WIDTH - 140.0;
    player.pos.y = 20.0;
    player.move_type = 'H';
    player.physics = 'A';
    player.state_type = 'A';
    for _ in 0..90 {
        if battle.fighters[0].state_no == ENGINE_STATE_ARENA_EXIT {
            break;
        }
        ticks(&mut battle, 1);
    }
    assert_eq!(battle.fighters[0].state_no, ENGINE_STATE_ARENA_EXIT);
    ticks(&mut battle, 120);
    assert!(!battle.fighters[0].alive);
    assert_eq!(battle.winner_side, 1);
    assert_eq!(battle.announce.as_ref().unwrap().text, "RING OUT");
}
