use super::*;
use crate::story::checkpoint::Checkpoint;
use crate::story::{Phase, StoryRun};

fn cleared(stage: usize) -> StoryRun {
    let mut run = StoryRun::default();
    run.stage = stage;
    run.phase = Phase::Cleared;
    run.campfire = crate::story::campfire::DONE;
    run.life = 0.5;
    run.score = 100;
    run
}

#[test]
fn branches_are_offered_only_after_neon_and_volcano() {
    assert_eq!(BRANCH_CLEARED, [1, 3]);
    assert_eq!(point_index(1), Some(0));
    assert_eq!(point_index(3), Some(1));
    assert_eq!(point_index(0), None);
    assert_eq!(point_index(2), None);
    assert_eq!(point_index(4), None);
    assert_eq!(max_choices(0), 0);
    assert_eq!(max_choices(2), 1);
    assert_eq!(max_choices(3), 1);
    assert_eq!(max_choices(4), 2);
}

#[test]
fn pending_waits_for_campfire_and_is_asked_once() {
    let mut run = cleared(2);
    run.campfire = 0;
    assert!(!pending(&run));
    run.campfire = crate::story::campfire::DONE;
    assert!(pending(&run));
    assert_eq!(apply(&mut run, 0), Some(()));
    assert!(!pending(&run));
    assert_eq!(apply(&mut run, 1), None);
    let mut wrong_stage = cleared(3);
    assert!(!pending(&wrong_stage));
    assert_eq!(apply(&mut wrong_stage, 0), None);
}

#[test]
fn main_road_recovers_life_and_keeps_the_standard_boss() {
    let mut run = cleared(2);
    assert_eq!(apply(&mut run, 0), Some(()));
    assert_eq!(run.branch_choices, vec![0]);
    assert_eq!(run.branch, 0);
    assert!((run.life - (0.5 + MAIN_LIFE)).abs() < 1e-6);
    assert_eq!(run.score, 100);
    assert_eq!(run.stage_boss_id("kaito"), "lian");
    assert!(!alternate(&run));
}

#[test]
fn alternate_road_scores_and_swaps_the_next_boss() {
    let mut run = cleared(2);
    assert_eq!(apply(&mut run, 1), Some(()));
    assert_eq!(run.branch_choices, vec![1]);
    assert_eq!(run.branch, 1);
    assert_eq!(run.score, 100 + ALT_SCORE);
    assert!((run.life - 0.5).abs() < 1e-6);
    assert_eq!(run.stage_boss_id("kaito"), "shion");
    run.wave = run.stage_wave_count();
    assert_eq!(run.foes("kaito"), vec!["shion"]);
    assert!(alternate(&run));
}

#[test]
fn second_branch_after_volcano_replaces_the_final_boss() {
    let mut run = cleared(4);
    run.branch_choices = vec![0];
    assert!(pending(&run));
    assert_eq!(apply(&mut run, 1), Some(()));
    assert_eq!(run.branch_choices, vec![0, 1]);
    assert_eq!(run.stage_boss_id("kfm"), "kaito");
    run.wave = run.stage_wave_count();
    assert_eq!(run.foes("kfm"), vec!["kaito"]);
    let mut standard = cleared(4);
    standard.branch_choices = vec![0];
    assert_eq!(apply(&mut standard, 0), Some(()));
    assert_eq!(standard.stage_boss_id("kfm"), "valdric");
}

#[test]
fn clearing_the_next_stage_resets_the_active_route() {
    let mut run = cleared(2);
    run.phase = Phase::Intro;
    run.branch_choices = vec![1];
    run.branch = 1;
    run.wave = run.stage_def().waves.len();
    assert_eq!(run.won_fight(0, 1.0), crate::story::Next::StageCleared);
    assert_eq!(run.stage, 3);
    assert_eq!(run.branch, 0);
    assert_eq!(run.branch_choices, vec![1]);
}

#[test]
fn invalid_choices_are_rejected() {
    let mut run = cleared(2);
    assert_eq!(apply(&mut run, 2), None);
    assert_eq!(apply(&mut run, 255), None);
    assert!(run.branch_choices.is_empty());
    assert!(valid_choices(&[0, 1], 4));
    assert!(valid_choices(&[0], 2));
    assert!(!valid_choices(&[2], 2));
    assert!(!valid_choices(&[0, 1], 2));
    assert!(!valid_choices(&[0], 1));
}

#[test]
fn active_from_choices_matches_the_stage_after_each_branch() {
    assert_eq!(active_from_choices(1, &[]), 0);
    assert_eq!(active_from_choices(2, &[1]), 1);
    assert_eq!(active_from_choices(3, &[1]), 0);
    assert_eq!(active_from_choices(4, &[1, 1]), 1);
    assert_eq!(active_from_choices(4, &[1, 0]), 0);
}

fn checkpoint_json(stage: usize, arena: &str, pacts: &str, branch: &str) -> String {
    format!(
        r#"{{"version":3,"campaign":"default","fighter":"umf:kaito","palette":1,"stage":{stage},"arena":"{arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":{pacts}{branch}}}"#
    )
}

#[test]
fn checkpoint_keeps_branch_choice_and_active_route() {
    let chosen = checkpoint_json(2, "bamboo", "[0,1]", r#","branch":1,"branch_choices":[1]"#);
    let parsed: Checkpoint = serde_json::from_str(&chosen).expect("v3 checkpoint parses");
    let run = parsed.restore().expect("chosen branch restores");
    assert_eq!(run.branch_choices, vec![1]);
    assert_eq!(run.branch, 1);
    assert_eq!(run.phase, Phase::Intro);
    assert!(alternate(&run));

    let pending_branch =
        checkpoint_json(2, "bamboo", "[0,1]", r#","branch":0,"branch_choices":[]"#);
    let parsed: Checkpoint =
        serde_json::from_str(&pending_branch).expect("pending checkpoint parses");
    let pending_run = parsed.restore().expect("pending branch restores");
    assert_eq!(pending_run.phase, Phase::Cleared);
    assert_eq!(pending_run.campfire, crate::story::campfire::DONE);
    assert!(pending(&pending_run));
}

#[test]
fn legacy_checkpoint_without_branch_fields_defaults_to_main_road() {
    let legacy = r#"{"version":2,"campaign":"default","fighter":"umf:kaito","palette":1,"stage":4,"arena":"dojo","score":900,"life":0.7,"credits":3,"seed":11,"pacts":[0,1,0]}"#;
    let parsed: Checkpoint = serde_json::from_str(legacy).expect("v2 checkpoint parses");
    let run = parsed.restore().expect("legacy v2 restores");
    assert_eq!(run.branch_choices, vec![0, 0]);
    assert_eq!(run.branch, 0);
    assert!(!alternate(&run));
    assert_eq!(run.stage_boss_id("kaito"), "valdric");
}

#[test]
fn corrupt_branch_data_is_rejected() {
    for branch in [
        r#","branch":2,"branch_choices":[0]"#,
        r#","branch":0,"branch_choices":[2]"#,
        r#","branch":0,"branch_choices":[0,1]"#,
    ] {
        let json = checkpoint_json(2, "bamboo", "[0,1]", branch);
        let parsed: Checkpoint = serde_json::from_str(&json).expect("corrupt checkpoint parses");
        assert!(
            parsed.restore().is_none(),
            "branch {branch} must be rejected"
        );
    }
}
