use super::record::SETS_KEPT;
use super::*;

#[test]
fn rank_moves_through_thresholds() {
    assert_eq!(rank(0).index, 0);
    assert_eq!(rank(39).index, 0);
    assert_eq!(rank(40).index, 1);
    let mid = rank(80);
    assert_eq!(mid.index, 1);
    assert!((mid.progress - 0.5).abs() < 1e-6);
    assert_eq!(rank(9999).index, 6);
    assert!(rank(9999).next.is_none());
}

#[test]
fn sets_update_streaks_and_roster() {
    let mut r = Record::default();
    r.apply_set(true, "kaito", "garan");
    r.apply_set(true, "kaito", "volta");
    r.apply_set(false, "sylene", "garan");
    r.apply_set(true, "kaito", "garan");
    assert_eq!(r.matches, 4);
    assert_eq!(r.wins, 3);
    assert_eq!(r.streak, 1);
    assert_eq!(r.best_streak, 2);
    assert_eq!(r.xp, 10 + 10 + 3 + 10);
    assert_eq!(r.top_roster(1), vec![("kaito", 3)]);
    assert_eq!(r.rivals["garan"], [2, 1]);
    assert_eq!(r.sets.len(), 4);
    assert!(r.sets[0].won);
}

#[test]
fn sets_history_is_capped() {
    let mut r = Record::default();
    for _ in 0..(SETS_KEPT + 5) {
        r.apply_set(true, "kaito", "garan");
    }
    assert_eq!(r.sets.len(), SETS_KEPT);
}

#[test]
fn match_history_keeps_mode_duration_and_date() {
    let mut r = Record::default();
    r.apply_set(true, "kaito", "garan");
    r.set_latest_meta("Arcade", 95, "2026-12-25");
    assert_eq!(r.sets[0].mode, "Arcade");
    assert_eq!(r.sets[0].seconds, 95);
    assert_eq!(r.sets[0].date, "2026-12-25");
    let back = Record::parse(&serde_json::to_string(&r).unwrap());
    assert_eq!(back.sets[0], r.sets[0]);
}

#[test]
fn old_sets_without_mode_or_duration_still_load() {
    let old = Record::parse(
        r#"{"wins":1,"matches":1,"sets":[{"won":true,"fighter":"kaito","rival":"garan"}]}"#,
    );
    assert_eq!(old.sets.len(), 1);
    assert_eq!(old.sets[0].mode, "");
    assert_eq!(old.sets[0].seconds, 0);
    assert_eq!(old.sets[0].date, "");
}

#[test]
fn achievements_level_by_tiers() {
    let mut r = Record::default();
    for _ in 0..10 {
        r.apply_set(true, "kaito", "garan");
    }
    let list = achievements(&r);
    assert_eq!(list[0].level(), 2);
    assert_eq!(list[0].next_tier(), Some(50));
    assert_eq!(list[2].level(), 3);
    assert_eq!(list[4].level(), 1);
}

#[test]
fn broken_saved_text_falls_back_to_empty_record() {
    assert_eq!(Record::parse("{not json"), Record::default());
    let card = Record::parse(r#"{"card":{"name":"Ana"}}"#).card;
    assert_eq!(card.name, "Ana");
    assert_eq!(card.flag, "BR");
}

#[test]
fn a_corrupt_card_is_kept_aside_before_starting_over() {
    let mut kept = None;
    let r = Record::parse_or_keep("{\"wins\": 12, \"matches\": ", |bad| {
        kept = Some(bad.to_string())
    });
    assert_eq!(r, Record::default());
    assert_eq!(kept.as_deref(), Some("{\"wins\": 12, \"matches\": "));
    let mut touched = false;
    let r = Record::parse_or_keep("{\"wins\": 3, \"matches\": 5}", |_| touched = true);
    assert_eq!((r.wins, r.matches, touched), (3, 5, false));
}
