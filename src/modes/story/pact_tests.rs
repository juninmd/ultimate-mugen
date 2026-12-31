use super::*;
use crate::story::checkpoint::Checkpoint;
use crate::story::{helper, HelperPick, Phase, StoryRun, STAGES};
use ume_native::LocalText;

const LANGS: [&str; 3] = ["en", "pt", "es"];

fn slots(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('}') else { break };
        out.push(&rest[..end]);
        rest = &rest[end + 1..];
    }
    out
}

fn complete(label: &str, text: &LocalText) {
    assert!(!text.0.is_empty(), "{label} has no translations");
    let mut forms = Vec::new();
    for lang in LANGS {
        let line = text
            .0
            .get(lang)
            .unwrap_or_else(|| panic!("{label} lacks {lang}"));
        assert!(!line.trim().is_empty(), "{label} has an empty {lang}");
        forms.push(slots(line));
    }
    assert_eq!(
        forms[0], forms[1],
        "{label} placeholders differ between en and pt"
    );
    assert_eq!(
        forms[0], forms[2],
        "{label} placeholders differ between en and es"
    );
}

#[test]
fn every_pact_stage_and_ending_is_complete_in_three_languages() {
    let script = script();
    assert!(script.stages.len() >= PACT_STAGES);
    for (index, stage) in script.stages.iter().enumerate().take(PACT_STAGES) {
        for (field, text) in [
            ("witness", &stage.witness),
            ("title", &stage.title),
            ("prompt", &stage.prompt),
            ("left_label", &stage.left_label),
            ("left_blurb", &stage.left_blurb),
            ("left_witness", &stage.left_witness),
            ("right_label", &stage.right_label),
            ("right_blurb", &stage.right_blurb),
            ("right_witness", &stage.right_witness),
        ] {
            complete(&format!("stage {index} {field}"), text);
        }
        assert_ne!(stage.left_label.pick("en"), stage.right_label.pick("en"));
    }
    for key in ["lantern", "iron", "shadow"] {
        complete(
            &format!("{key} rooftop line"),
            script.rooftop.get(key).expect("rooftop line"),
        );
        let ending = script.endings.get(key).expect("ending text");
        complete(&format!("{key} ending title"), &ending.title);
        complete(&format!("{key} ending page"), &ending.page);
    }
}

#[test]
fn a_pact_is_asked_once_after_each_of_the_first_three_stages() {
    let mut run = StoryRun::default();
    assert!(!pending(&run));
    run.phase = Phase::Cleared;
    run.stage = 1;
    assert!(pending(&run));
    assert!(choose(&mut run.pacts, 0, 0).is_some());
    assert!(!pending(&run));
    assert!(choose(&mut run.pacts, 0, 1).is_none());
    run.stage = 2;
    assert!(pending(&run));
    assert!(choose(&mut run.pacts, 1, 1).is_some());
    run.stage = 3;
    assert!(pending(&run));
    assert!(choose(&mut run.pacts, 2, 1).is_some());
    assert!(!pending(&run));
    run.stage = 4;
    run.phase = Phase::Cleared;
    assert!(!pending(&run));
    assert!(choose(&mut run.pacts, 3, 0).is_none());
}

#[test]
fn decisions_change_the_next_stage_crowd_helper_and_street() {
    let mut run = StoryRun::default();
    run.stage = 1;
    run.wave = 0;
    run.pacts.choices = vec![1];
    let foes = run.foes("kaito");
    assert_eq!(foes.len(), 3);
    assert_eq!(foes.last().copied(), Some("npc_razor"));
    run.wave = 1;
    assert_eq!(run.foes("kaito").len(), 3);

    run.stage = 2;
    run.wave = 0;
    run.pacts.choices = vec![0, 0];
    assert_eq!(helper::active(&run), Some("shion"));
    assert_eq!(helper_pool(&run.pacts, 2, 0), Some(&["shion"][..]));
    let pool = helper_pool(&run.pacts, 2, 0).unwrap();
    let free = |hero: &str, boss: &str| pool.iter().copied().find(|&id| id != hero && id != boss);
    assert_eq!(free("kaito", "lian"), Some("shion"));
    assert_eq!(free("shion", "lian"), None);
    assert_eq!(free("lian", "shion"), None);
    run.wave = 1;
    assert_eq!(helper::active(&run), None);
    assert_eq!(run.foes("kaito").len(), 3);

    run.stage = 3;
    run.wave = 0;
    run.pacts.choices = vec![0, 1, 0];
    assert_eq!(helper::active(&run), Some("suzume"));
    assert!(calms_street(&run.pacts, 3));
    assert!(calms_street(&Pacts { choices: vec![0] }, 1));
    assert!(!calms_street(&Pacts { choices: vec![1] }, 1));

    run.stage = 4;
    run.pacts.choices = vec![0, 0, 1];
    assert!(boss_life(&run, 1.5) < 1.5);
    run.pacts.choices = vec![0, 0, 0];
    assert!((boss_life(&run, 1.5) - 1.5).abs() < 1e-6);
}

#[test]
fn the_tally_picks_the_lantern_iron_or_shadow_ending() {
    assert_eq!(
        ending(&Pacts {
            choices: vec![0, 0, 0]
        }),
        Ending::Lantern
    );
    assert_eq!(
        ending(&Pacts {
            choices: vec![1, 1, 1]
        }),
        Ending::Shadow
    );
    assert_eq!(
        ending(&Pacts {
            choices: vec![0, 1, 0]
        }),
        Ending::Iron
    );
    assert_eq!(
        ending(&Pacts {
            choices: vec![1, 0, 0]
        }),
        Ending::Iron
    );
    let lantern = ending_page(&Pacts {
        choices: vec![0, 0, 0],
    });
    for lang in LANGS {
        let title = ending_text(Ending::Lantern).unwrap().title.pick(lang);
        assert!(lantern.pick(lang).contains(title), "{lang}");
    }
}

#[test]
fn witness_and_rooftop_lines_follow_the_choices() {
    let mut run = StoryRun::default();
    run.stage = 1;
    run.pacts.choices = vec![0];
    let quiet = witness_line(&run).expect("witness");
    run.pacts.choices = vec![1];
    let loud = witness_line(&run).expect("witness");
    assert_ne!(quiet.1, loud.1);
    assert!(!quiet.0.is_empty() && !quiet.1.is_empty());
    assert!(witness_line(&StoryRun::default()).is_none());

    let mut line_for = |choices: Vec<u8>| {
        run.pacts.choices = choices;
        crate::story::prefight::fill(rooftop_template(&run), "Kaito", "Valdric")
    };
    let lantern = line_for(vec![0, 0, 0]);
    let iron = line_for(vec![0, 1, 0]);
    let shadow = line_for(vec![1, 1, 1]);
    assert_ne!(lantern, iron);
    assert_ne!(iron, shadow);
    for line in [lantern, iron, shadow] {
        assert!(line.contains("Valdric"));
        assert!(!line.contains('{'));
    }
    assert!(crate::story::pact::complete(&run.pacts));
    assert!(!crate::story::pact::complete(&Pacts {
        choices: vec![1, 0]
    }));
}
