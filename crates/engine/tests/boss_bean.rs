use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::{Event, Match, ARENA_PLATFORMS, BEAN_RESPAWN_TICKS, BEAN_SPOTS};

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

fn stand_on_bean(m: &mut Match, i: usize) {
    let (x, y) = m.elixir.as_ref().map(|b| (b.x, b.y)).unwrap();
    let f = &mut m.fighters[i];
    f.pos.x = x;
    f.pos.y = y;
    f.vel.y = 0.0;
}

fn eaten(m: &Match) -> usize {
    m.events
        .iter()
        .filter(|e| matches!(e, Event::Elixir { .. }))
        .count()
}

#[test]
fn the_boss_map_has_a_healing_bean_on_a_top_slab_instead_of_the_elixir() {
    let m = boss_match();
    let bean = m.elixir.as_ref().expect("bean placed");
    assert!(bean.bean && !bean.taken());
    assert_eq!((bean.x, bean.y), BEAN_SPOTS[0]);
    let slabs = m.arena_layout().platforms;
    assert!(BEAN_SPOTS
        .iter()
        .all(|&(x, y)| slabs.iter().any(|p| p.0 <= x && x <= p.1 && p.2 == y)));
    assert!(m.arena_layout().platforms.iter().all(|p| p.2 >= bean.y));
    assert_ne!(m.arena_layout().platforms, &ARENA_PLATFORMS[..]);
}

#[test]
fn a_hurt_squad_fighter_eats_it_and_heals_to_full_then_it_hides() {
    let mut m = boss_match();
    let max = m.fighters[0].life_max;
    m.fighters[0].life = max * 0.2;
    stand_on_bean(&mut m, 0);
    m.events.clear();
    m.tick(&[0, 0]);
    assert_eq!(eaten(&m), 1);
    assert_eq!(m.fighters[0].life_max, max, "healing, not a bigger bar");
    assert!(m.fighters[0].life >= max - 1.0);
    assert!(m.elixir.as_ref().unwrap().taken());
}

#[test]
fn a_fighter_at_full_life_and_the_boss_leave_it_alone() {
    let mut m = boss_match();
    stand_on_bean(&mut m, 0);
    let b = m.boss_index().unwrap();
    m.fighters[b].life *= 0.5;
    stand_on_bean(&mut m, b);
    m.events.clear();
    m.tick(&[0, 0]);
    assert_eq!(eaten(&m), 0);
    assert!(!m.elixir.as_ref().unwrap().taken());
}

#[test]
fn it_grows_back_on_the_other_side_after_thirty_seconds() {
    let mut m = boss_match();
    m.fighters[0].life *= 0.5;
    stand_on_bean(&mut m, 0);
    m.tick(&[0, 0]);
    assert!(m.elixir.as_ref().unwrap().taken());
    m.fighters[0].pos.x = -190.0;
    m.fighters[0].pos.y = 0.0;
    for _ in 0..BEAN_RESPAWN_TICKS - 5 {
        m.tick(&[0, 0]);
    }
    assert!(m.elixir.as_ref().unwrap().taken());
    for _ in 0..10 {
        m.tick(&[0, 0]);
    }
    let bean = m.elixir.as_ref().unwrap();
    assert!(!bean.taken());
    assert_eq!((bean.x, bean.y), BEAN_SPOTS[1]);
}
