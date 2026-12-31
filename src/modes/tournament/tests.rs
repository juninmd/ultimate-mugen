use super::*;

fn bracket() -> Bracket {
    Bracket::new(3, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 5, 4, 42, |i| {
        100.0 + i as f32
    })
}

#[test]
fn the_player_opens_the_bracket_against_a_different_fighter() {
    let b = bracket();
    assert_eq!(b.rounds[0].len(), ENTRANTS);
    assert_eq!(b.player(), 3);
    assert_ne!(b.foe(), Some(3));
    assert_eq!(b.rounds[0].iter().filter(|e| **e == Some(3)).count(), 1);
}

#[test]
fn winning_three_rounds_makes_the_player_champion() {
    let mut b = bracket();
    for expected in [1, 2] {
        b.won_round();
        assert_eq!(b.round, expected);
        assert_eq!(b.phase, Phase::Ready);
        assert_eq!(b.rounds[expected][0], Some(3));
    }
    b.won_round();
    assert_eq!(b.phase, Phase::Champion);
    assert_eq!(b.champion(), Some(3));
}

#[test]
fn losing_still_resolves_the_whole_bracket_without_the_player() {
    let mut b = bracket();
    b.won_round();
    b.lost_round();
    assert_eq!(b.phase, Phase::Eliminated);
    assert_eq!(
        b.round, 1,
        "the header names the round the player lost in, not the final"
    );
    assert!(b.champion().is_some_and(|c| c != 3));
    assert!(b.rounds.iter().all(|r| r.iter().all(|e| e.is_some())));
}

#[test]
fn the_bracket_is_deterministic_for_a_seed_and_the_cpu_ladder_gets_harder() {
    let (mut a, mut b) = (bracket(), bracket());
    a.won_round();
    b.won_round();
    assert_eq!(a, b);
    assert!(a.ai_level() > bracket().ai_level());
}

#[test]
fn tiny_rosters_still_fill_every_slot() {
    let b = Bracket::new(0, &[0, 1], 1, 8, 1, |_| 1.0);
    assert!(b.rounds[0].iter().all(|e| e.is_some()));
    assert_eq!(b.ai_level(), 7);
}
