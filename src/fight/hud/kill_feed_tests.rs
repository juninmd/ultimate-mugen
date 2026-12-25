use super::*;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};

fn arena() -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    for (name, side) in [("Kaito", 0), ("Shion", 1), ("Garan", 1)] {
        let mut def = CharDef::empty(name);
        def.name = name.into();
        m.add_player(Arc::new(def), side, 0, 1);
    }
    m.power_arena = true;
    m.round_state = 2;
    for f in m.fighters.iter_mut() {
        f.alive = true;
        f.life = f.life_max.max(1.0);
    }
    m
}

#[test]
fn a_knockout_names_the_fighter_who_landed_the_last_hit() {
    let mut m = arena();
    let mut feed = KillFeed::default();
    feed.observe(&m);
    assert!(feed.entries().is_empty());
    m.fighters[1].last_hit_by = Some(m.fighters[0].id);
    m.fighters[1].life = 0.0;
    m.fighters[1].alive = false;
    feed.observe(&m);
    let e = &feed.entries()[0];
    assert_eq!(e.victim, "Shion");
    assert_eq!(e.killer.as_ref().map(|k| k.0.as_str()), Some("Kaito"));
    assert!(!e.ring_out);
    feed.observe(&m);
    assert_eq!(feed.entries().len(), 1, "one line per elimination");
}

#[test]
fn falling_off_the_arena_is_a_ring_out_even_without_a_hit() {
    let mut m = arena();
    let mut feed = KillFeed::default();
    feed.observe(&m);
    m.fighters[2].state_no = ENGINE_STATE_ARENA_EXIT;
    feed.observe(&m);
    let e = &feed.entries()[0];
    assert_eq!(e.victim, "Garan");
    assert!(e.ring_out && e.killer.is_none());
}

#[test]
fn a_respawned_fighter_can_be_eliminated_again_and_old_lines_fade_out() {
    let mut m = arena();
    let mut feed = KillFeed::default();
    m.fighters[1].alive = false;
    feed.observe(&m);
    m.fighters[1].alive = true;
    m.game_time += 10;
    feed.observe(&m);
    m.fighters[1].alive = false;
    feed.observe(&m);
    assert_eq!(feed.entries().len(), 2);
    m.game_time += SHOW_TICKS;
    feed.observe(&m);
    assert!(feed.entries().is_empty());
}

#[test]
fn only_the_arena_modes_keep_a_feed_and_it_never_grows_past_five_lines() {
    let mut m = arena();
    let mut feed = KillFeed::default();
    feed.observe(&m);
    for _ in 0..4 {
        for i in 1..3 {
            m.fighters[i].alive = false;
        }
        feed.observe(&m);
        for i in 1..3 {
            m.fighters[i].alive = true;
        }
        feed.observe(&m);
    }
    assert_eq!(feed.entries().len(), MAX_LINES);
    m.power_arena = false;
    feed.observe(&m);
    assert!(feed.entries().is_empty());
}

#[test]
fn only_ring_outs_landed_by_the_squad_count_for_the_daily_challenge() {
    let mut m = arena();
    let mut feed = KillFeed::default();
    feed.observe(&m);
    m.fighters[2].state_no = ENGINE_STATE_ARENA_EXIT;
    feed.observe(&m);
    assert_eq!(feed.squad_ring_outs(), 0, "a fall with no hit is nobody's");
    m.fighters[1].last_hit_by = Some(m.fighters[0].id);
    m.fighters[1].state_no = ENGINE_STATE_ARENA_EXIT;
    feed.observe(&m);
    assert_eq!(feed.squad_ring_outs(), 1);
}
