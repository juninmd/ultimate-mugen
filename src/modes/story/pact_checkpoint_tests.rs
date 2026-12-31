use super::*;
use crate::story::checkpoint::Checkpoint;
use crate::story::{HelperPick, Phase, StoryRun, STAGES};

#[test]
fn checkpoint_round_trips_pacts_and_migrates_legacy_saves() {
    let base = StoryRun::default();
    let campaign = base.script().campaign.id.clone();
    let mut probe = StoryRun::default();
    probe.stage = 1;
    let arena = probe.stage_arena().to_string();
    let parse = |json: String| -> Option<Checkpoint> { serde_json::from_str(&json).ok() };

    let legacy = parse(format!(
        r#"{{"version":1,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":1,"arena":"{arena}","score":900,"life":0.7,"credits":3,"seed":11}}"#
    ))
    .expect("legacy checkpoint parses");
    let run = legacy.restore().expect("legacy save migrates");
    assert!(run.pacts.choices.is_empty());
    assert_eq!(run.phase, Phase::Cleared);
    assert!(pending(&run));

    let mut probe_two = StoryRun::default();
    probe_two.stage = 2;
    let arena_two = probe_two.stage_arena().to_string();
    let legacy_two = parse(format!(
        r#"{{"version":1,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":2,"arena":"{arena_two}","score":900,"life":0.7,"credits":3,"seed":11}}"#
    ))
    .expect("legacy stage two parses");
    let mut migrated = legacy_two.restore().expect("legacy stage two migrates");
    assert_eq!(migrated.pacts.choices, vec![0]);
    assert_eq!(migrated.phase, Phase::Cleared);
    assert!(pending(&migrated));
    assert!(choose(&mut migrated.pacts, 1, 1).is_some());
    assert!(!pending(&migrated));

    let v2 = parse(format!(
        r#"{{"version":2,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":1,"arena":"{arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":[1],"mercy":true}}"#
    ))
    .expect("v2 checkpoint parses");
    let restored = v2.restore().expect("v2 save restores");
    assert_eq!(restored.pacts.choices, vec![1]);
    assert_eq!(restored.mercy, Some(true));
    assert_eq!(restored.phase, Phase::Intro);
    assert!(!pending(&restored));

    let pending_v2 = parse(format!(
        r#"{{"version":2,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":1,"arena":"{arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":[]}}"#
    ))
    .expect("pending checkpoint parses");
    assert_eq!(
        pending_v2.restore().expect("pending restores").phase,
        Phase::Cleared
    );

    let mut last = StoryRun::default();
    last.stage = 4;
    let last_arena = last.stage_arena().to_string();
    let boss_wave = last.stage_wave_count();
    let mid = parse(format!(
        r#"{{"version":2,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":4,"arena":"{last_arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":[0,1,0],"mercy":false,"wave":{boss_wave},"prefight":3,"helper":{{"Chosen":"shion"}}}}"#
    ))
    .expect("mid-boss checkpoint parses");
    let restored_mid = mid.restore().expect("mid-boss checkpoint restores");
    assert_eq!(restored_mid.wave, boss_wave);
    assert_eq!(restored_mid.prefight, 3);
    assert_eq!(restored_mid.helper, HelperPick::Chosen("shion".into()));
    assert_eq!(restored_mid.mercy, Some(false));
    let bad_wave = parse(format!(
        r#"{{"version":2,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":4,"arena":"{last_arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":[0,1,0],"wave":99}}"#
    ))
    .expect("bad wave parses");
    assert!(bad_wave.restore().is_none());
    let bad_helper = parse(format!(
        r#"{{"version":2,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":4,"arena":"{last_arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":[0,1,0],"helper":{{"Chosen":""}}}}"#
    ))
    .expect("bad helper parses");
    assert!(bad_helper.restore().is_none());

    for bad in ["[2]", "[0,1]"] {
        let corrupt = parse(format!(
            r#"{{"version":2,"campaign":"{campaign}","fighter":"umf:kaito","palette":1,"stage":1,"arena":"{arena}","score":900,"life":0.7,"credits":3,"seed":11,"pacts":{bad}}}"#
        ))
        .expect("corrupt checkpoint parses");
        assert!(corrupt.restore().is_none(), "pacts {bad} must be rejected");
    }
    assert_eq!(STAGES.len(), 5);
}
