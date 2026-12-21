use super::Survival;

#[test]
fn difficulty_climbs_every_two_rounds() {
    let mut s = Survival::default();
    let start = s.ai_level(4);
    s.round = 3;
    assert!(s.ai_level(4) > start);
    s.round = 40;
    assert_eq!(s.ai_level(8), 8, "the AI level is capped at 8");
}

#[test]
fn score_banks_the_fight_and_the_round_bonus() {
    let mut s = Survival::default();
    s.advance(250, 35);
    assert_eq!(s.score, 1_250, "fight score plus the round-1 clear bonus");
    assert_eq!(s.round, 2);
    s.advance(1_000, 35);
    assert_eq!(s.score, 1_250 + 2_000 + 1_000);
}

#[test]
fn recovery_is_partial_and_clamped() {
    let mut s = Survival::default();
    s.life = 0.2;
    s.recover(35);
    assert!((s.life - 0.55).abs() < 1e-6);
    s.recover(100);
    assert_eq!(s.life, 1.0, "life never goes above the bar");
    s.life = 0.0;
    s.recover(0);
    assert_eq!(s.life, 0.0, "0% recovery keeps the bar where it was");
}

#[test]
fn a_negative_fight_score_never_subtracts() {
    let s = Survival::default();
    assert!(s.payout(-500) >= 0);
}

#[test]
fn losing_the_first_fight_counts_zero_wins() {
    let mut s = Survival::default();
    assert_eq!(s.fights_won(), 0, "the round you lose is not a win");
    s.advance(0, 0);
    s.advance(0, 0);
    assert_eq!(s.fights_won(), 2);
}
