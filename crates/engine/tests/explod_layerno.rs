use crate::support;
use support::*;

fn cns(extra: &str) -> String {
    format!("
[Statedef 700]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 700, fx]
type = Explod
trigger1 = Time = 0
anim = 0
id = 5
{extra}
")
}

fn on_top(extra: &str) -> bool {
    let mut m = duel(mugen_char("a", &cns(extra)), mugen_char("b", ""));
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    m.explods.iter().find(|e| e.id == 5).expect("explod").on_top
}

#[test]
fn layerno_one_matches_ontop() {
    assert!(on_top("layerno = 1"));
    assert!(on_top("ontop = 1"));
    assert!(!on_top("layerno = 0"));
    assert!(!on_top(""));
}

fn layer_of(extra: &str) -> (bool, bool) {
    let mut m = duel(mugen_char("a", &cns(extra)), mugen_char("b", ""));
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    let e = m.explods.iter().find(|e| e.id == 5).expect("explod");
    (e.on_top, e.under)
}

#[test]
fn layerno_minus_one_draws_behind_fighters_and_wins_over_ontop() {
    assert_eq!(layer_of("layerno = -1"), (false, true));
    assert_eq!(layer_of("layerno = -1\nontop = 1"), (false, true));
    assert_eq!(layer_of("layerno = 0"), (false, false));
}

fn shadow_of(extra: &str) -> Option<[f32; 3]> {
    let mut m = duel(mugen_char("a", &cns(extra)), mugen_char("b", ""));
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    m.explods.iter().find(|e| e.id == 5).expect("explod").shadow
}

#[test]
fn shadow_parses_rgb_and_defaults_to_none() {
    assert_eq!(shadow_of("shadow = 255,0,128"), Some([1.0, 0.0, 128.0 / 255.0]));
    assert_eq!(shadow_of("shadow = 0, 0, 0"), Some([0.0, 0.0, 0.0]));
    assert_eq!(shadow_of("shadow = -1"), None);
    assert_eq!(shadow_of("shadow = -1,-1,-1"), None);
    assert_eq!(shadow_of("shadow = 10,20"), None);
    assert_eq!(shadow_of("shadow = 10,20,30,40"), None);
    assert_eq!(shadow_of("shadow = a,b,c"), None);
    assert_eq!(shadow_of(""), None);
}
