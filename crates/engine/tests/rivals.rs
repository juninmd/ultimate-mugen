use crate::support::fighters::compiled as def;

#[test]
fn matchup_bonus_only_applies_against_the_named_rival() {
    let suzume = def("suzume");
    assert!(suzume.rivals.attack_against("oboro") > 1.0);
    assert_eq!(suzume.rivals.attack_against("kaito"), 1.0);
}

#[test]
fn fighters_without_rivals_are_unchanged() {
    let d = def("npc_brute");
    assert!(d.rivals.is_empty());
    assert_eq!(d.rivals.attack_against("kaito"), 1.0);
}

#[test]
fn a_line_comes_in_the_language_of_the_player_and_falls_back_to_the_base_one() {
    let entry = serde_json::from_str(
        r#"{"kind":"family","intro":"Hello","taunt":"Bye","translations":{"pt":{"intro":"Oi"}}}"#,
    )
    .unwrap();
    let rivals = ume_engine::rivals::Rivals::new("a", &[("b".to_string(), entry)].into());
    assert_eq!(rivals.line_in("b", false, "pt"), Some("Oi"));
    assert_eq!(rivals.line_in("b", true, "pt"), Some("Bye"));
    assert_eq!(rivals.line_in("b", false, "es"), Some("Hello"));
    assert_eq!(rivals.line_in("c", false, "pt"), None);
}
