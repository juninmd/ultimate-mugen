use super::*;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::fighter::Fighter;

fn fighter(side: usize, change: impl Fn(&mut CharDef)) -> Fighter {
    let mut def = CharDef::empty("anyone");
    change(&mut def);
    Fighter::new(side as u32 + 1, Arc::new(def), side, 1)
}

fn told(side: usize, intro: [&str; 2]) -> Fighter {
    let line = |text: &str| serde_json::json!({ "en": text });
    let speech =
        serde_json::json!({ "intro": intro.map(line), "taunt": [line("Is that your punch?")] });
    fighter(side, |def| {
        def.speech = serde_json::from_value(speech.clone()).unwrap()
    })
}

#[test]
fn nobody_mocks_a_blow_before_the_first_one() {
    let (one, two) = (told(0, ["Hello", "Hi"]), told(1, ["Welcome", "Ready"]));
    for pick in 0..4 {
        assert!(["Welcome", "Ready"].contains(&line(&two, &one, true, pick).as_str()));
    }
}

#[test]
fn a_mirror_match_never_repeats_the_line_that_was_just_said() {
    let twin = |side| told(side, ["Hello", "Hi"]);
    let plain = |side| {
        fighter(side, |def| {
            (def.intro, def.taunt) = ("I am the one.".into(), "Too slow.".into())
        })
    };
    for pick in 0..4 {
        assert_ne!(
            line(&twin(0), &twin(1), false, pick),
            line(&twin(1), &twin(0), true, pick)
        );
        assert_ne!(
            line(&plain(0), &plain(1), false, pick),
            line(&plain(1), &plain(0), true, pick)
        );
    }
}
