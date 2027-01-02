use super::{
    pool_slot, LeagueState, Report, Series, Tier, LOSS_LP, PERFECT_BONUS, SERIES_NEED,
    STREAK_BONUS, THRESHOLDS, WIN_LP,
};

#[test]
fn wins_grant_lp_and_perfect_bonus() {
    let mut s = LeagueState::default();
    let r = s.apply(true, false);
    assert_eq!(r.lp_delta, WIN_LP);
    assert_eq!(s.lp, WIN_LP as u32);
    assert!(!r.series_started);
    let r = s.apply(true, true);
    assert_eq!(r.lp_delta, WIN_LP + PERFECT_BONUS);
    assert_eq!(s.wins, 2);
    assert!(r.perfect);
}

#[test]
fn streak_bonus_kicks_in_and_loss_resets_it() {
    let mut s = LeagueState::default();
    s.apply(true, false);
    s.apply(true, false);
    assert_eq!(s.streak, 2);
    let before = s.lp;
    let r = s.apply(true, false);
    assert_eq!(r.lp_delta, WIN_LP + STREAK_BONUS);
    assert_eq!(s.lp, before + (WIN_LP + STREAK_BONUS) as u32);
    assert_eq!(s.best_streak, 3);
    s.apply(false, false);
    assert_eq!(s.streak, 0);
    assert_eq!(s.best_streak, 3);
}

#[test]
fn crossing_a_threshold_starts_a_promotion_series() {
    let mut s = LeagueState {
        lp: 390,
        ..Default::default()
    };
    let r = s.apply(true, false);
    assert!(r.series_started);
    assert_eq!(s.tier(), Tier::Bronze);
    assert_eq!(s.lp, THRESHOLDS[1] - 1);
    assert_eq!(s.series, Some(Series::default()));
    assert_eq!(s.series_target(), Some(Tier::Silver));
}

#[test]
fn promotion_series_needs_two_wins_and_promotes() {
    let mut s = LeagueState {
        lp: 380,
        series: Some(Series::default()),
        ..Default::default()
    };
    let r = s.apply(true, false);
    assert!(r.promoted.is_none());
    assert!(s.series.is_some());
    assert_eq!(s.series.unwrap().wins, 1);
    let r = s.apply(true, false);
    assert_eq!(r.promoted, Some(Tier::Silver));
    assert_eq!(s.tier(), Tier::Silver);
    assert_eq!(s.lp, THRESHOLDS[1]);
    assert!(s.series.is_none());
}

#[test]
fn two_series_losses_fail_promotion_and_drop_below_the_gate() {
    let mut s = LeagueState {
        lp: THRESHOLDS[1] - 1,
        series: Some(Series::default()),
        ..Default::default()
    };
    s.apply(false, false);
    assert!(s.series.is_some());
    let r = s.apply(false, false);
    assert!(r.series_failed);
    assert!(r.promoted.is_none());
    assert_eq!(s.tier(), Tier::Bronze);
    assert!(s.lp < THRESHOLDS[1]);
    assert_eq!(s.series, None);
    assert_eq!(SERIES_NEED, 2);
}

#[test]
fn floor_shield_blocks_losses_at_the_tier_floor() {
    let mut s = LeagueState {
        lp: 30,
        ..Default::default()
    };
    let r = s.apply(false, false);
    assert_eq!(r.lp_delta, -(LOSS_LP as i32));
    assert_eq!(s.lp, 10);
    assert!(!r.floor_protected);
    let r = s.apply(false, false);
    assert_eq!(s.lp, 0);
    assert_eq!(r.lp_delta, -10);
    assert!(r.floor_protected);
    let r = s.apply(false, false);
    assert_eq!(s.lp, 0);
    assert_eq!(r.lp_delta, 0);
    assert!(r.floor_protected);
    let mut silver = LeagueState {
        lp: THRESHOLDS[1] + 10,
        ..Default::default()
    };
    assert_eq!(silver.tier(), Tier::Silver);
    let r = silver.apply(false, false);
    assert_eq!(silver.lp, THRESHOLDS[1]);
    assert_eq!(r.lp_delta, -10);
    assert!(r.floor_protected);
    let r = silver.apply(false, false);
    assert_eq!(silver.lp, THRESHOLDS[1]);
    assert_eq!(r.lp_delta, 0);
    assert!(r.floor_protected);
}

#[test]
fn master_tier_keeps_gaining_lp_with_no_series() {
    let mut s = LeagueState {
        lp: THRESHOLDS[5] + 40,
        ..Default::default()
    };
    let r = s.apply(true, false);
    assert_eq!(s.tier(), Tier::Master);
    assert!(r.promoted.is_none());
    assert!(!r.series_started);
    assert_eq!(s.lp, THRESHOLDS[5] + 40 + WIN_LP as u32);
    assert_eq!(s.progress(), 1.0);
}

#[test]
fn progress_tracks_the_current_tier_span() {
    let s = LeagueState {
        lp: 650,
        ..Default::default()
    };
    assert_eq!(s.tier(), Tier::Silver);
    let span = (THRESHOLDS[2] - THRESHOLDS[1]) as f32;
    let want = (650.0 - THRESHOLDS[1] as f32) / span;
    assert!((s.progress() - want).abs() < 1e-4);
    assert_eq!(
        LeagueState {
            lp: 0,
            ..Default::default()
        }
        .progress(),
        0.0
    );
}

#[test]
fn report_is_plain_copy_data_for_the_hub_banner() {
    let r = Report {
        won: true,
        lp_delta: 34,
        streak: 3,
        ..Default::default()
    };
    let clone = r;
    assert_eq!(clone, r);
}

#[test]
fn opponent_slots_cycle_and_wrap() {
    assert_eq!(pool_slot(0, 0, 5), 0);
    assert_eq!(pool_slot(4, 1, 5), 0);
    assert_eq!(pool_slot(2, 4, 5), 1);
    assert_eq!(pool_slot(3, 1, 0), 0);
}

#[test]
fn state_round_trips_through_json() {
    let s = LeagueState {
        lp: 1234,
        wins: 11,
        losses: 7,
        streak: 2,
        best_streak: 5,
        matches: 18,
        series: Some(Series { wins: 1, losses: 0 }),
        opponent: 3,
    };
    let text = serde_json::to_string(&s).unwrap();
    let back: LeagueState = serde_json::from_str(&text).unwrap();
    assert_eq!(back, s);
    let partial: LeagueState = serde_json::from_str("{\"lp\":820}").unwrap();
    assert_eq!(partial.lp, 820);
    assert_eq!(partial.wins, 0);
}
