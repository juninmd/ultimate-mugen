use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::{CharDef, FormInfo};
use ume_engine::matchs::Match;

const FIRST_BODY: &str = "
[Statedef -2]
[State -2, Remember]
type = VarSet
trigger1 = !IsHelper
var(3) = 7
[State -2, Colors]
type = RemapPal
trigger1 = !IsHelper
source = 1,1
dest = 1,8
[State -2, Companion]
type = Helper
trigger1 = !IsHelper && NumHelper(50) = 0
id = 50
stateno = 0
";

const SECOND_BODY: &str = "
[Statedef -2]
[State -2, Which Form]
type = VarSet
trigger1 = !IsHelper
var(4) = 100 + Form
[State -2, Strength]
type = AttackMulSet
trigger1 = !IsHelper
value = 2
";

fn link(target: Option<Arc<CharDef>>, target_form: u8, attack: f32) -> FormInfo {
    FormInfo {
        name: "Link".into(),
        cost: 100.0,
        attack,
        defense: 1.1,
        target,
        target_form,
        look: None,
    }
}

fn second_body() -> Arc<CharDef> {
    let mut body = mugen_char("second", SECOND_BODY);
    Arc::get_mut(&mut body)
        .unwrap()
        .constants
        .insert("data.attack".into(), 300.0);
    body
}

fn bout(forms: Vec<FormInfo>) -> Match {
    let mut hero = mugen_char("first", FIRST_BODY);
    Arc::get_mut(&mut hero).unwrap().forms = forms;
    let mut m = duel(hero, mugen_char("foe", ""));
    ticks(&mut m, 3);
    m.fighters[0].power = 3000.0;
    m
}

#[test]
fn a_linked_form_starts_clean_in_the_body_of_the_other_fighter() {
    let mut m = bout(vec![link(Some(second_body()), 0, 1.5)]);
    assert_eq!((m.fighters[0].vars[3], m.fighters[0].remap.len()), (7, 1));
    assert!(m.fighters.iter().any(|f| f.is_helper));
    let life = m.fighters[0].life;

    assert!(m.try_transform(0));
    assert_eq!(m.fighters[0].def.name, "second");
    ticks(&mut m, 2);
    let hero = &m.fighters[0];
    assert_eq!(
        hero.vars[3], 0,
        "the numbers of the first script mean nothing to the second"
    );
    assert!(hero.remap.is_empty());
    assert!(
        !m.fighters.iter().any(|f| f.is_helper),
        "nothing of the first body stays on screen"
    );
    assert_eq!(
        (hero.life, hero.power),
        (life, 3000.0 - 100.0 + hero.power - 2900.0)
    );
}

#[test]
fn the_other_script_reads_the_form_the_link_asks_for() {
    for (asked, target_form) in [(100, 0), (102, 2)] {
        let mut m = bout(vec![
            link(None, 0, 1.0),
            link(Some(second_body()), target_form, 1.0),
        ]);
        assert!(m.try_transform(0));
        m.fighters[0].ctrl = true;
        m.pause = None;
        assert!(m.try_transform(0));
        ticks(&mut m, 2);
        assert_eq!(m.fighters[0].form, 2);
        assert_eq!(m.fighters[0].vars[4], asked);
    }
}

#[test]
fn a_script_that_sets_its_own_strength_keeps_the_gain_of_the_link() {
    let mut m = bout(vec![link(Some(second_body()), 0, 1.5)]);
    assert!(m.try_transform(0));
    ticks(&mut m, 2);
    assert!(
        (m.fighters[0].attack_mul - 2.0 * 3.0 * 1.5).abs() < 1e-3,
        "{}",
        m.fighters[0].attack_mul
    );
}

#[test]
fn going_back_returns_the_first_body_with_its_own_strength() {
    let mut m = bout(vec![link(Some(second_body()), 0, 1.5)]);
    let before = m.fighters[0].attack_mul;
    assert!(m.try_transform(0));
    m.fighters[0].revert_form();
    assert_eq!(m.fighters[0].def.name, "first");
    assert!(
        (m.fighters[0].attack_mul - before).abs() < 1e-3,
        "{} {before}",
        m.fighters[0].attack_mul
    );
}

#[test]
fn the_strength_a_script_set_stays_in_the_body_that_set_it() {
    let mut third = mugen_char("third", "");
    Arc::get_mut(&mut third)
        .unwrap()
        .constants
        .insert("data.attack".into(), 180.0);
    let mut m = bout(vec![
        link(Some(second_body()), 0, 1.0),
        link(Some(third), 0, 1.0),
    ]);
    let before = m.fighters[0].attack_mul;
    assert!(m.try_transform(0));
    m.fighters[0].ctrl = true;
    m.pause = None;
    ticks(&mut m, 2);
    assert!(
        (m.fighters[0].attack_mul - 6.0).abs() < 1e-3,
        "{}",
        m.fighters[0].attack_mul
    );
    m.fighters[0].ctrl = true;
    assert!(m.try_transform(0));
    assert_eq!(m.fighters[0].def.name, "third");
    assert!(
        (m.fighters[0].attack_mul - 1.8).abs() < 1e-3,
        "{}",
        m.fighters[0].attack_mul
    );
    m.fighters[0].revert_form();
    assert!((m.fighters[0].attack_mul - before).abs() < 1e-3);
}

#[test]
fn the_wheel_offers_every_link_and_draws_it_with_its_own_colors() {
    let (second, third) = (second_body(), second_body());
    let m = bout(vec![
        link(Some(second.clone()), 0, 1.0),
        link(Some(third.clone()), 0, 1.0),
    ]);
    assert!(
        Arc::ptr_eq(&m.costume_of_form(0, 1), &second)
            && Arc::ptr_eq(&m.costume_of_form(0, 2), &third)
    );
    assert!(m.colors_of_form(0, 2).is_empty());
    assert_eq!(m.colors_of_form(0, 0), m.fighters[0].remap);
}

#[test]
fn a_linked_fighter_has_the_same_size_as_when_it_is_picked() {
    let mut second = second_body();
    Arc::get_mut(&mut second).unwrap().local_w = 640.0;
    let mut m = bout(vec![link(Some(second), 0, 1.0)]);
    m.fighters[0].size_overrides = vec![("size.xscale".into(), 3.0)];
    assert!(m.try_transform(0));
    assert_eq!(m.fighters[0].lscl, 0.5);
    assert!(m.fighters[0].size_overrides.is_empty());
    m.fighters[0].revert_form();
    assert_eq!(m.fighters[0].lscl, 1.0);
}

#[test]
fn the_defense_of_a_link_replaces_the_one_of_the_forms_before() {
    let own = FormInfo {
        defense: 1.5,
        ..link(None, 0, 1.0)
    };
    let mut m = bout(vec![own, link(Some(second_body()), 0, 1.0)]);
    let before = m.fighters[0].defence_mul;
    for gain in [1.5, 1.1] {
        assert!(m.try_transform(0));
        assert!(
            (m.fighters[0].defence_mul - before * gain).abs() < 1e-3,
            "{}",
            m.fighters[0].defence_mul
        );
        m.fighters[0].ctrl = true;
        m.pause = None;
    }
    m.fighters[0].revert_form();
    assert!(
        (m.fighters[0].defence_mul - before).abs() < 1e-3,
        "{}",
        m.fighters[0].defence_mul
    );
}
