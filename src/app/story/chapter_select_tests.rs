use super::prepare_replay;
use crate::story::{branch, pact, Phase, StoryRun, STAGES};

fn cleared_run() -> StoryRun {
    let mut run = StoryRun::default();
    run.stage = 4;
    run.wave = 2;
    run.score = 9000;
    run.life = 0.3;
    run.credits = 1;
    run.phase = Phase::Cleared;
    run.mercy = Some(true);
    run.prefight = 2;
    run.briefing = 3;
    run.approach = 2;
    run.campfire = 9;
    run.chapter_seen = 7;
    run.pacts.choices = vec![1, 0, 1];
    run.branch_choices = vec![1, 0];
    run.branch = 0;
    run
}

#[test]
fn replay_resets_transient_state_and_keeps_progress() {
    let run = prepare_replay(cleared_run(), 2);
    assert_eq!(run.stage, 2);
    assert_eq!(run.wave, 0);
    assert_eq!(run.phase, Phase::Intro);
    assert_eq!(run.score, 9000);
    assert_eq!(run.life, 0.3);
    assert_eq!(run.credits, 1);
    assert_eq!(run.mercy, None);
    assert_eq!(run.prefight, 0);
    assert_eq!(run.briefing, 0);
    assert_eq!(run.approach, 0);
    assert_eq!(run.campfire, 0);
    assert_eq!(run.chapter_seen, 0);
}

#[test]
fn replay_trims_choices_to_selected_chapter() {
    let run = prepare_replay(cleared_run(), 1);
    assert_eq!(run.pacts.choices, vec![1]);
    assert!(pact::valid_choices(&run.pacts.choices));
    assert_eq!(run.branch_choices, Vec::<u8>::new());
    assert!(branch::valid_choices(&run.branch_choices, run.stage));
    assert_eq!(run.branch, 0);
}

#[test]
fn replay_keeps_branch_for_target_stage() {
    let run = prepare_replay(cleared_run(), 2);
    assert_eq!(run.branch_choices, vec![1]);
    assert_eq!(run.branch, branch::Road::Alternate.key());
}

#[test]
fn replay_clamps_stage_to_last_arena() {
    let run = prepare_replay(cleared_run(), 99);
    assert_eq!(run.stage, STAGES.len() - 1);
}
