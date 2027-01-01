use super::*;
use super::*;

fn sample() -> Vec<(usize, String)> {
    vec![
        (1, "oboro".into()),
        (2, "garan".into()),
        (3, "valdric".into()),
    ]
}

#[test]
fn run_starts_at_first_boss() {
    let run = BossRushRun::new(&sample());
    assert_eq!(run.total(), 3);
    assert_eq!(run.wins(), 0);
    assert_eq!(run.phase, Phase::Ladder);
    assert_eq!(run.current().unwrap().boss_id, "oboro");
    assert_eq!(run.current().unwrap().modifier, RushModifier::WarmUp);
}

#[test]
fn modifiers_escalate_by_round() {
    assert_eq!(RushModifier::for_round(0), RushModifier::WarmUp);
    assert_eq!(RushModifier::for_round(1), RushModifier::Overclock);
    assert_eq!(RushModifier::for_round(8), RushModifier::FinalReckoning);
}

#[test]
fn winning_advances_and_carries_life() {
    let mut run = BossRushRun::new(&sample());
    let done = run.won_fight(1000, 0.4, 0.1, 600);
    assert!(!done);
    assert_eq!(run.wins(), 1);
    assert_eq!(run.phase, Phase::Ladder);
    assert!((run.life - 0.5).abs() < 0.001);
    assert!(run.score > 1000);
}

#[test]
fn clearing_last_boss_marks_victory() {
    let mut run = BossRushRun::new(&[(1, "oboro".into())]);
    let done = run.won_fight(500, 0.8, 0.1, 300);
    assert!(done);
    assert_eq!(run.phase, Phase::Victory);
    assert!(run.score >= 500 + FIGHT_BONUS + 250 + CLEAR_BONUS);
}

#[test]
fn loss_marks_defeated_and_keeps_score() {
    let mut run = BossRushRun::new(&sample());
    run.won_fight(1000, 0.5, 0.1, 100);
    let before = run.score;
    run.lost_fight(200, 50);
    assert_eq!(run.phase, Phase::Defeated);
    assert_eq!(run.score, before + 200);
    assert_eq!(run.wins(), 1);
}

#[test]
fn retry_restores_ladder_with_some_life() {
    let mut run = BossRushRun::new(&sample());
    run.life = 0.1;
    run.lost_fight(0, 0);
    run.retry_current();
    assert_eq!(run.phase, Phase::Ladder);
    assert!(run.life >= 0.35);
}

#[test]
fn new_record_requires_positive_and_greater() {
    assert!(!BossRushRun::is_new_record(0, 0));
    assert!(BossRushRun::is_new_record(10, 0));
    assert!(!BossRushRun::is_new_record(10, 10));
    assert!(BossRushRun::is_new_record(11, 10));
}
