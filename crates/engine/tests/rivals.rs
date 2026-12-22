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
