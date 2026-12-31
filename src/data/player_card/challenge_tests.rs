use super::challenges::todays;
use super::{mastery, Bout, Goal, Record, DAILY_SLOTS, MAX_LEVEL};

fn roster() -> Vec<String> {
    ["umf:kaito", "umf:lian", "umf:garan"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn win(fighter: &str) -> Bout {
    Bout {
        won: true,
        fighter: fighter.into(),
        best_combo: 2,
        life_pct: 30,
        seconds: 80,
        ..Bout::default()
    }
}

#[test]
fn the_day_picks_three_different_goals_the_same_way_every_time() {
    for seed in 0..200u64 {
        let list = todays(seed, &roster());
        assert_eq!(list.len(), DAILY_SLOTS);
        assert_eq!(list, todays(seed, &roster()));
        for (i, a) in list.iter().enumerate() {
            assert!(list[i + 1..].iter().all(|b| b.goal != a.goal));
            assert!(a.need >= 1 && a.reward > 0);
        }
    }
    let goals = |seed| {
        todays(seed, &roster())
            .iter()
            .map(|c| c.goal)
            .collect::<Vec<_>>()
    };
    assert!((1..50u64).any(|s| goals(s) != goals(0)));
}

#[test]
fn an_empty_roster_never_asks_to_win_with_someone() {
    for seed in 0..200u64 {
        assert!(todays(seed, &[]).iter().all(|c| c.goal != Goal::WinWith));
    }
}

#[test]
fn a_challenge_finishes_once_and_a_new_day_starts_over() {
    let seed = (0..500u64)
        .find(|&s| todays(s, &roster()).iter().any(|c| c.goal == Goal::Wins))
        .unwrap();
    let mut r = Record::default();
    let need = todays(seed, &roster())
        .iter()
        .find(|c| c.goal == Goal::Wins)
        .unwrap()
        .need;
    let mut finished = 0;
    for _ in 0..need + 2 {
        let reward = r.apply_bout(
            &win("umf:kaito"),
            "umf:garan",
            "2026-12-23",
            seed,
            &roster(),
        );
        finished += reward
            .finished
            .iter()
            .filter(|c| c.goal == Goal::Wins)
            .count();
    }
    assert_eq!(finished, 1);
    r.apply_bout(
        &win("umf:kaito"),
        "umf:garan",
        "2026-12-24",
        seed,
        &roster(),
    );
    assert_eq!(r.daily.date, "2026-12-24");
    assert!(r.daily.done.iter().filter(|&&d| d).count() < DAILY_SLOTS);
}

#[test]
fn every_bout_trains_the_fighter_used_and_challenges_add_a_bonus() {
    let mut r = Record::default();
    let seed = (0..500u64)
        .find(|&s| {
            todays(s, &roster())
                .iter()
                .all(|c| c.goal != Goal::Wins && c.goal != Goal::Combo)
        })
        .unwrap();
    let plain = r.apply_bout(
        &Bout {
            won: false,
            fighter: "umf:lian".into(),
            ..Bout::default()
        },
        "umf:garan",
        "d",
        seed,
        &roster(),
    );
    assert_eq!((plain.xp_before, plain.xp_after), (0, 4));
    assert!(plain.finished.is_empty());
    let boss = Bout {
        won: true,
        fighter: "umf:lian".into(),
        boss: true,
        life_pct: 100,
        seconds: 10,
        best_combo: 9,
        arena_kos: 20,
        ..Bout::default()
    };
    let big = r.apply_bout(&boss, "umf:garan", "d", seed, &roster());
    let bonus: u32 = big.finished.iter().map(|c| c.reward).sum();
    assert!(bonus > 0);
    assert_eq!(big.xp_after, 4 + 12 + bonus);
    assert_eq!(r.fighter_xp_of("umf:lian"), big.xp_after);
    assert_eq!(r.fighter_xp_of("umf:kaito"), 0);
}

#[test]
fn fighter_levels_climb_slower_the_higher_they_go() {
    assert_eq!(mastery(0).level, 1);
    assert_eq!(mastery(39).level, 1);
    assert_eq!(mastery(40).level, 2);
    assert_eq!(mastery(120).level, 3);
    assert_eq!(mastery(20).to_next, Some(20));
    assert_eq!(mastery(u32::MAX / 2).level, MAX_LEVEL);
    assert_eq!(mastery(u32::MAX / 2).to_next, None);
}

#[test]
fn only_a_win_against_the_daily_boss_can_set_the_daily_boss_record() {
    let mut r = Record::default();
    let bout = |won: bool, daily_boss: bool, squad: u32, seconds: u32| Bout {
        won,
        fighter: "umf:lian".into(),
        boss: true,
        daily_boss,
        squad,
        seconds,
        ..Bout::default()
    };
    assert!(r
        .apply_bout(&bout(false, true, 5, 90), "umf:garan", "d", 1, &roster())
        .boss_record
        .is_none());
    assert!(r
        .apply_bout(&bout(true, false, 5, 90), "umf:garan", "d", 1, &roster())
        .boss_record
        .is_none());
    let first = r
        .apply_bout(&bout(true, true, 5, 90), "umf:garan", "d", 1, &roster())
        .boss_record;
    assert_eq!(first.map(|b| (b.squad, b.seconds)), Some((5, 90)));
    assert!(r
        .apply_bout(&bout(true, true, 5, 120), "umf:garan", "d", 1, &roster())
        .boss_record
        .is_none());
    assert_eq!(
        r.boss_best.of("d", "umf:garan").map(|b| b.seconds),
        Some(90)
    );
    let text = serde_json::to_string(&r).unwrap();
    assert_eq!(
        Record::parse(&text).boss_best,
        r.boss_best,
        "the record survives a save and load"
    );
}

#[test]
fn the_arena_goals_count_team_battles_and_ring_outs() {
    let pick = |goal: Goal| {
        (0..2000u64)
            .find_map(|s| todays(s, &roster()).into_iter().find(|c| c.goal == goal))
            .unwrap()
    };
    let teams = pick(Goal::TeamsWin);
    let rings = pick(Goal::RingOuts);
    let bout = |won, teams, ring_outs| Bout {
        won,
        teams,
        ring_outs,
        ..Bout::default()
    };
    assert_eq!(teams.gain(&bout(true, 3, 0)), 1);
    assert_eq!(teams.gain(&bout(true, 2, 0)), 0);
    assert_eq!(teams.gain(&bout(false, 4, 0)), 0);
    assert_eq!(rings.gain(&bout(false, 0, 2)), 2);
    assert!((3..=5).contains(&rings.need));
}
