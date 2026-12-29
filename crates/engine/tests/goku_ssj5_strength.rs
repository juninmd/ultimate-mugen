use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::{CharDef, FormInfo};
use ume_engine::matchs::Match;

const LEVEL: f32 = 170.0;
const WANTED: f32 = 290.0;
const STRENGTH: &str = include_str!("../../../assets/chars/scripts/goku_ssj4_size_and_power.cns");
const FORMS: &str = include_str!("../../../assets/chars/scripts/goku_ssj4_forms.cns");
const NEXT_BODY: &str = include_str!("../../../assets/chars/scripts/goku_after_ssj5.cns");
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

fn form(attack: f32, defense: f32, target: Option<Arc<CharDef>>) -> FormInfo {
    FormInfo {
        name: "Form".into(),
        cost: 100.0,
        attack,
        defense,
        target,
        target_form: 0,
        look: None,
    }
}

fn worn(form_count: usize) -> Match {
    let next = mugen_char("next", NEXT_BODY);
    let mut hero = mugen_char("hero", &format!("{STRENGTH}\n{FORMS}"));
    Arc::get_mut(&mut hero).unwrap().forms = vec![
        form(1.3, 1.2, None),
        form(1.312, 1.3, None),
        form(1.0, 1.35, Some(next)),
    ];
    let mut m = duel(hero, mugen_char("foe", PUNCH));
    for _ in 0..form_count {
        let f = &mut m.fighters[0];
        (f.power, f.ctrl) = (3000.0, true);
        m.pause = None;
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
fn the_last_own_form_reaches_the_level_of_the_instinct() {
    let strength = worn(2).fighters[0].attack_mul / worn(0).fighters[0].attack_mul;
    assert!(
        (strength * LEVEL - WANTED).abs() < 1.0,
        "{}",
        strength * LEVEL
    );
}

#[test]
fn the_last_own_form_takes_less_than_the_first_body_blow_after_blow() {
    let bare = blow(&mut worn(0));
    let mut m = worn(2);
    let first = blow(&mut m);
    m.fighters[0].defence_mul = 1.0;
    ticks(&mut m, 60);
    let later = blow(&mut m);
    assert!(first > 0.0 && first < bare * 0.75, "{first} against {bare}");
    assert_eq!(later, first);
}

#[test]
fn the_skin_stays_behind_when_another_body_comes() {
    let m = worn(3);
    assert_eq!(m.fighters[0].def.name, "next");
    assert_eq!(m.fighters[0].defence_mul, 1.3);
}

#[test]
fn the_skin_goes_away_with_the_form() {
    let mut m = worn(2);
    m.fighters[0].revert_form();
    ticks(&mut m, 2);
    assert_eq!(m.fighters[0].defence_mul, 1.0);
}

#[test]
fn the_screen_warns_of_extra_damage_only_while_there_is_some() {
    let warned = worn(1).fighters[0].unguarded_damage();
    assert!((warned - 1.15).abs() < 1e-3, "{warned}");
    assert!(worn(2).fighters[0].unguarded_damage() < 1.0);
}
