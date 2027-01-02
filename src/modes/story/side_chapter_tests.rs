use super::*;
use crate::story::{campfire, pact, Phase, StoryRun};

fn run_after_pact(stage: usize, side: u8) -> StoryRun {
    let mut run = StoryRun::default();
    run.stage = stage + 1;
    run.phase = Phase::Cleared;
    run.campfire = campfire::DONE;
    run.pacts.choices = (0..stage).map(|_| 0u8).collect();
    pact::choose(&mut run.pacts, stage, side).unwrap();
    run
}

fn run_after_road(point: usize, road: u8) -> StoryRun {
    let mut run = StoryRun::default();
    let cleared = branch::BRANCH_CLEARED[point];
    run.stage = cleared + 1;
    run.phase = Phase::Cleared;
    run.campfire = campfire::DONE;
    run.pacts.choices = vec![0; cleared.min(pact::PACT_STAGES)];
    run.branch_choices = (0..point).map(|_| 0u8).collect();
    run.branch_choices.push(road);
    run
}

#[test]
fn no_side_chapter_by_default() {
    let run = StoryRun::default();
    assert_eq!(pending(&run, "umf:kfm"), None);
}

#[test]
fn pact_choice_unlocks_a_side_chapter() {
    let run = run_after_pact(0, 0);
    assert_eq!(pending(&run, "umf:kfm"), Some(Kind::Pact(0)));
    let scene = scene(&run, "umf:kfm", "Kung Fu Man").unwrap();
    assert!(
        scene.title.contains("Lanterna")
            || scene.title.contains("Lantern")
            || scene.title.contains("Linterna")
    );
    assert!(scene.lines.len() >= 3);
}

#[test]
fn pact_choice_variant_changes_with_side() {
    let a = build(Kind::Pact(0), &run_after_pact(0, 0), "kfm", "Kung Fu Man");
    let b = build(Kind::Pact(0), &run_after_pact(0, 1), "kfm", "Kung Fu Man");
    assert_ne!(a.title, b.title);
    assert_ne!(a.guest, b.guest);
    assert_ne!(a.lines, b.lines);
}

#[test]
fn road_choice_unlocks_a_side_chapter() {
    let run = run_after_road(0, 1);
    assert_eq!(pending(&run, "umf:kfm"), Some(Kind::Road(0)));
    let scene = scene(&run, "kfm", "Kung Fu Man").unwrap();
    assert!(
        scene.title.contains("Desvio")
            || scene.title.contains("Detour")
            || scene.title.contains("Desvío")
    );
}

#[test]
fn road_main_and_alternate_have_different_scenes() {
    let run = run_after_road(0, 0);
    let a = build(Kind::Road(0), &run, "kfm", "Kung Fu Man");
    let b = build(Kind::Road(0), &run_after_road(0, 1), "kfm", "Kung Fu Man");
    assert_ne!(a.title, b.title);
    assert_ne!(a.lines, b.lines);
}

#[test]
fn mark_seen_prevents_repeat() {
    let mut run = run_after_pact(1, 0);
    assert_eq!(pending(&run, "umf:kfm"), Some(Kind::Pact(1)));
    mark_seen(&mut run, Kind::Pact(1));
    assert_eq!(pending(&run, "umf:kfm"), None);
}

#[test]
fn road_seen_bit_does_not_block_pact() {
    let mut run = run_after_pact(0, 0);
    mark_seen(&mut run, Kind::Road(0));
    assert_eq!(pending(&run, "umf:kfm"), Some(Kind::Pact(0)));
}

#[test]
fn reward_applies() {
    let mut run = run_after_pact(2, 0);
    let scene = scene(&run, "kfm", "Kung Fu Man").unwrap();
    let life = run.life;
    let score = run.score;
    apply_reward(&mut run, &scene);
    assert!(run.life >= life);
    assert!(run.score >= score);
    assert!(run.life > life || run.score > score);
}

#[test]
fn hero_line_is_character_specific() {
    let kfm = build(
        Kind::Pact(0),
        &run_after_pact(0, 0),
        "umf:kfm",
        "Kung Fu Man",
    );
    let other = build(Kind::Pact(0), &run_after_pact(0, 0), "umf:ryu", "Ryu");
    assert!(kfm.lines.iter().any(|l| l.contains("Kung Fu Man")));
    assert!(other.lines.iter().any(|l| l.contains("Ryu")));
    assert_ne!(kfm.lines[1], other.lines[1]);
}

#[test]
fn pending_requires_campfire_done_and_cleared_phase() {
    let mut run = run_after_pact(0, 0);
    run.campfire = 0;
    assert_eq!(pending(&run, "umf:kfm"), None);
    run.campfire = campfire::DONE;
    run.phase = Phase::Intro;
    assert_eq!(pending(&run, "umf:kfm"), None);
}

#[test]
fn rematch_chapter_builds_when_debt_exists() {
    use crate::modes::rivalry;
    let hero = "umf:test_side_rematch_hero";
    let rival = "umf:test_side_rematch_rival";
    let _ = rivalry::mark_debt(hero, rival);
    let mut run = StoryRun::default();
    run.stage = 1;
    run.phase = Phase::Cleared;
    run.campfire = campfire::DONE;
    assert_eq!(pending(&run, hero), Some(Kind::Rematch));
    let scene = scene(&run, hero, "Tester").unwrap();
    assert_eq!(
        scene.title,
        crate::modes::rivalry::vendetta::rematch_chapter_title()
    );
    assert!(scene.lines.iter().any(|l| l.contains("Tester")));
    assert!(scene.reward_score > 0);
    mark_seen(&mut run, Kind::Rematch);
    assert_ne!(pending(&run, hero), Some(Kind::Rematch));
}
