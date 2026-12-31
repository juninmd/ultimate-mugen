use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::FormInfo;
use ume_engine::matchs::Match;

const COLORS: &str = "
[Statedef -2]

[State -2, Plain]
type = RemapPal
trigger1 = !IsHelper && Form = 0
source = 1,1
dest = 1,1

[State -2, Crimson]
type = RemapPal
trigger1 = !IsHelper && Form = 1
source = 1,1
dest = 1,8

[State -2, Silver]
type = RemapPal
trigger1 = !IsHelper && Form >= 2
source = 1,1
dest = 1,7

[State -2, Glint]
type = RemapPal
trigger1 = Time = 0 && Var(5) := 7
source = 2,1
dest = 2,9

[State -2, Dice]
type = RemapPal
trigger1 = Form = 2 && Random < 0
source = 3,1
dest = 3,2
";

fn form(target: Option<Arc<ume_engine::chardef::CharDef>>) -> FormInfo {
    FormInfo {
        name: "Form".into(),
        cost: 500.0,
        attack: 1.0,
        defense: 1.0,
        target,
        target_form: 1,
        look: None,
    }
}

fn bout(forms: Vec<FormInfo>) -> Match {
    let mut hero = mugen_char("hero", COLORS);
    Arc::get_mut(&mut hero).unwrap().forms = forms;
    let mut m = duel(hero, mugen_char("foe", ""));
    ticks(&mut m, 3);
    m
}

#[test]
fn the_preview_of_every_form_wears_the_colors_the_fighter_gets_after_transforming() {
    let mut m = bout(vec![form(None), form(None)]);
    for from in 0..3 {
        m.fighters[0].form = from;
        ticks(&mut m, 2);
        let promised: Vec<_> = (0..3).map(|to| m.colors_of_form(0, to)).collect();
        for (to, promised) in promised.into_iter().enumerate() {
            let mut after = m.clone();
            after.fighters[0].form = to as u8;
            ticks(&mut after, 2);
            assert_eq!(
                promised, after.fighters[0].remap,
                "from form {from} to form {to}"
            );
        }
    }
    assert!(
        m.colors_of_form(0, 2).contains(&((1, 1), (1, 7))),
        "the silver look"
    );
}

#[test]
fn looking_at_a_form_changes_nothing_in_the_match() {
    let m = bout(vec![form(None), form(None)]);
    let (random, var) = (m.clone().next_random(), m.fighters[0].remap.clone());
    for to in 0..3 {
        m.colors_of_form(0, to);
    }
    assert!(
        m.assigns.borrow().is_empty(),
        "a trigger that assigns must not run from a preview"
    );
    assert_eq!((m.next_random(), &m.fighters[0].remap), (random, &var));
}

#[test]
fn a_form_with_its_own_fighter_is_previewed_as_that_fighter() {
    let other = mugen_char("other", &COLORS.replace("dest = 1,8", "dest = 1,3"));
    let m = bout(vec![form(Some(other.clone())), form(None)]);
    assert!(Arc::ptr_eq(&m.costume_of_form(0, 1), &other));
    assert!(Arc::ptr_eq(
        &m.costume_of_form(0, 2),
        &m.fighters[0].base_def
    ));
    assert!(m.colors_of_form(0, 1).contains(&((1, 1), (1, 3))));
}
