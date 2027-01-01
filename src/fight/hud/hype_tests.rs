use super::*;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::{Announce, Match};

fn arena() -> Match {
    let def = Arc::new(CharDef::empty("akio"));
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def, 1, 0, 2);
    m
}

#[test]
fn first_hit_banner_triggers_once_per_round() {
    let mut m = arena();
    let mut h = Hype::default();
    m.first_attack = Some(0);
    h.observe(&m);
    let b = h.banner.expect("first hit");
    assert!(
        b.label.contains("FIRST") || b.label.contains("PRIMEIRO") || b.label.contains("PRIMER")
    );
    h.banner = None;
    h.observe(&m);
    assert!(h.banner.is_none());
    m.round_no = 2;
    m.first_attack = None;
    h.observe(&m);
    m.first_attack = Some(1);
    h.observe(&m);
    assert!(h.banner.is_some());
}

#[test]
fn counter_hit_banner_triggers_on_counter_landing() {
    let mut m = arena();
    let mut h = Hype::default();
    m.fighters[0].move_hit = 1;
    m.fighters[0].move_countered = 1;
    m.fighters[0].hit_count = 1;
    h.observe(&m);
    let b = h.banner.expect("counter");
    assert!(b.label.contains("COUNTER") || b.label.contains("CONTRA"));
    h.banner = None;
    m.fighters[0].move_countered = 2;
    h.observe(&m);
    assert!(h.banner.is_none());
}

#[test]
fn last_second_ko_beats_plain_comeback() {
    let mut m = arena();
    let mut h = Hype::default();
    m.timer = 300;
    m.winner_side = 0;
    m.fighters[0].life = 50.0;
    m.fighters[0].life_max = 1000.0;
    m.announce = Some(Announce {
        text: "K.O.".into(),
        time: 110,
        total: 110,
        kind: AnnounceKind::Ko,
    });
    h.observe(&m);
    let b = h.banner.expect("last second");
    assert!(b.label.contains("LAST") || b.label.contains("ÚLTIMO") || b.label.contains("SEGUNDO"));
}

#[test]
fn low_life_ko_calls_comeback() {
    let mut m = arena();
    let mut h = Hype::default();
    m.timer = 3000;
    m.winner_side = 1;
    m.fighters[1].life = 100.0;
    m.fighters[1].life_max = 1000.0;
    m.announce = Some(Announce {
        text: "K.O.".into(),
        time: 110,
        total: 110,
        kind: AnnounceKind::Ko,
    });
    h.observe(&m);
    let b = h.banner.expect("comeback");
    assert!(
        b.label.contains("COMEBACK") || b.label.contains("VIRADA") || b.label.contains("REMONT")
    );
}

#[test]
fn perfect_win_is_announced() {
    let mut m = arena();
    let mut h = Hype::default();
    m.round_time = 600;
    m.winner_side = 0;
    m.fighters[0].received_damage = 0.0;
    m.announce = Some(Announce {
        text: "P1 WINS".into(),
        time: 150,
        total: 150,
        kind: AnnounceKind::Win,
    });
    h.observe(&m);
    let b = h.banner.expect("perfect");
    assert!(b.label.contains("PERFECT") || b.label.contains("PERFEIT"));
}

#[test]
fn announce_banner_triggers_after_first_frame() {
    let mut m = arena();
    let mut h = Hype::default();
    m.timer = 300;
    m.winner_side = 0;
    m.fighters[0].life = 50.0;
    m.fighters[0].life_max = 1000.0;
    m.announce = Some(Announce {
        text: "K.O.".into(),
        time: 107,
        total: 110,
        kind: AnnounceKind::Ko,
    });
    h.observe(&m);
    assert!(h.banner.is_some(), "mid-announcement frame still triggers");
    h.banner = None;
    h.observe(&m);
    assert!(h.banner.is_none(), "same announcement does not retrigger");
}

#[test]
fn damaged_winner_is_not_perfect() {
    let mut m = arena();
    let mut h = Hype::default();
    m.round_time = 600;
    m.winner_side = 0;
    m.fighters[0].received_damage = 10.0;
    m.announce = Some(Announce {
        text: "P1 WINS".into(),
        time: 150,
        total: 150,
        kind: AnnounceKind::Win,
    });
    h.observe(&m);
    assert!(h.banner.is_none());
}
