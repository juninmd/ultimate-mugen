use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::FormInfo;
use ume_engine::matchs::Match;

const PUNCH: &str = "
[Statedef 200]
type = S
movetype = A
physics = S
anim = 200

[State 200, Punch]
type = HitDef
trigger1 = Time = 1
attr = S, NA
damage = 100
hitflag = MAF

[State 200, End]
type = ChangeState
trigger1 = Time > 20
value = 0
ctrl = 1
";

fn script(value: f32) -> String {
    format!("[Statedef 700]\ntype = S\nmovetype = I\nphysics = S\n\n[State 700, Defence]\ntype = DefenceMulSet\ntrigger1 = Time = 0\nvalue = {value}\n")
}

fn scripted(value: f32, forms: usize) -> Match {
    let mut hero = mugen_char("hero", &script(value));
    let form = |defense| FormInfo {
        name: "Form".into(),
        cost: 100.0,
        attack: 1.2,
        defense,
        target: None,
        target_form: 0,
        look: None,
    };
    Arc::get_mut(&mut hero).unwrap().forms = vec![form(1.2), form(1.25)];
    let mut m = duel(hero, mugen_char("foe", PUNCH));
    for _ in 0..forms {
        (m.fighters[0].power, m.fighters[0].ctrl) = (3000.0, true);
        assert!(m.try_transform(0));
        ticks(&mut m, 90);
    }
    m
}

fn blow(m: &mut Match) -> f32 {
    face_off(m, 40.0);
    enter(m, 0, 0);
    let before = m.fighters[0].life;
    enter(m, 1, 200);
    ticks(m, 6);
    before - m.fighters[0].life
}

#[test]
fn the_reset_of_the_common_states_keeps_the_defence_of_the_form() {
    let mut m = scripted(1.0, 2);
    let first = blow(&mut m);
    ticks(&mut m, 60);
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    assert!(first > 0.0);
    assert_eq!(blow(&mut m), first);
}

#[test]
fn without_a_form_the_reset_still_means_one() {
    let mut m = scripted(1.0, 0);
    m.fighters[0].defence_mul = 2.0;
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    assert_eq!(m.fighters[0].defence_mul, 1.0);
}

#[test]
fn a_defence_the_script_chooses_stays_as_written() {
    let mut m = scripted(3.0, 2);
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    assert_eq!(m.fighters[0].defence_mul, 3.0);
}
