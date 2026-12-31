use crate::support::fighters::{is_3d, native, roster};
use crate::support::{duel, enter, native_char, ticks};
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::awakening::{Aura, AwakeningLook, Emblem, Gift};
use ume_engine::chardef::{CharDef, FormInfo};
use ume_engine::matchs::Match;
use ume_native::compile_native;

fn look(aura: Aura) -> AwakeningLook {
    AwakeningLook {
        aura,
        emblem: Some(Emblem::Star),
        color: [255, 0, 0],
        accent: [255; 3],
    }
}

fn elemental(aura: Option<Aura>, cns: &str) -> Arc<CharDef> {
    let mut def = Arc::try_unwrap(native_char("elemental", cns)).ok().unwrap();
    def.awakening = aura.map(look);
    def.forms = (1..=2)
        .map(|n| FormInfo {
            name: format!("Form {n}"),
            cost: 0.0,
            attack: 1.3,
            defense: 1.25,
            target: None,
            target_form: 0,
            look: None,
        })
        .collect();
    Arc::new(def)
}

fn awakened(aura: Option<Aura>) -> Match {
    let mut m = duel(elemental(aura, ""), native_char("rival", ""));
    assert!(m.try_transform(0));
    ticks(&mut m, 75);
    m
}

#[test]
fn every_playable_fighter_awakens_with_its_own_emblem_in_its_own_element() {
    let mut owners: HashMap<Emblem, String> = HashMap::new();
    for (fighter, _) in roster().filter(|(fighter, _)| !fighter.npc && !is_3d(&fighter.id)) {
        let id = &fighter.id;
        let def = compile_native(&fighter, 1, false);
        let found = def
            .awakening
            .unwrap_or_else(|| panic!("{id} has no awakening look"));
        let emblem = found.emblem.unwrap_or_else(|| panic!("{id} has no emblem"));
        if let Some(owner) = owners.insert(emblem, id.clone()) {
            panic!("{id} and {owner} share the emblem {emblem:?}");
        }
        let declared = fighter
            .profile
            .as_ref()
            .and_then(|profile| profile.element.clone());
        let mut only_profile = (*fighter).clone();
        only_profile.awakening = None;
        if declared.is_some() {
            assert_eq!(
                compile_native(&only_profile, 1, false)
                    .awakening
                    .map(|look| look.aura),
                Some(found.aura),
                "{id} awakens outside its element"
            );
        }
    }
}

#[test]
fn a_later_form_can_look_different_from_the_first() {
    let def = Arc::new(compile_native(&native("suzume"), 1, false));
    let mut m = duel(def.clone(), def);
    m.fighters[0].form = 1;
    let first = m.fighters[0].awakening_look().unwrap();
    m.fighters[0].form = 2;
    assert_ne!(m.fighters[0].awakening_look().unwrap().color, first.color);
}

#[test]
fn the_element_only_helps_while_transformed() {
    let mut m = duel(elemental(Some(Aura::Fire), ""), native_char("rival", ""));
    assert_eq!(m.fighters[0].awakening_gift(), Gift::NONE);
    assert!(m.try_transform(0));
    assert_eq!(m.fighters[0].awakening_gift(), Gift::of(Aura::Fire, 1));
    m.fighters[0].revert_form();
    assert_eq!(m.fighters[0].awakening_gift(), Gift::NONE);
}

#[test]
fn each_element_changes_the_number_it_promises() {
    let plain = awakened(None);
    let base = &plain.fighters[0];
    let with = |aura: Aura| awakened(Some(aura));
    let ratio = |ours: f32, theirs: f32| ours / theirs;
    assert!(
        (ratio(
            with(Aura::Fire).fighters[0].effective_attack(),
            base.effective_attack()
        ) - 1.05)
            .abs()
            < 1e-3
    );
    assert!(
        (ratio(
            with(Aura::Wind).fighters[0].form_speed_multiplier(),
            base.form_speed_multiplier()
        ) - 1.05)
            .abs()
            < 1e-3
    );
    assert!((with(Aura::Earth).fighters[0].exposed_damage_multiplier() - 1.075).abs() < 1e-3);
    assert!(with(Aura::Lightning).fighters[0].power > base.power + 5.0);
}

#[test]
fn water_heals_without_passing_the_maximum() {
    let mut m = awakened(Some(Aura::Water));
    m.fighters[0].life = 500.0;
    ticks(&mut m, 100);
    assert!(
        (m.fighters[0].life - 505.0).abs() < 0.5,
        "{}",
        m.fighters[0].life
    );
    m.fighters[0].life = m.fighters[0].life_max - 0.01;
    ticks(&mut m, 60);
    assert_eq!(m.fighters[0].life, m.fighters[0].life_max);
}

const PUNCH: &str = "[Statedef 200]\ntype = S\nmovetype = A\nphysics = S\nanim = 200\nctrl = 0\n[State 200, hit]\ntype = HitDef\ntrigger1 = Time = 0\nattr = S, NA\ndamage = 100\nhitflag = MAF\nguardflag = MA\npausetime = 1,1\nground.velocity = 0\n";

fn trade(aura: Option<Aura>, side: usize) -> (f32, f32) {
    let mut m = duel(elemental(aura, PUNCH), native_char("rival", PUNCH));
    crate::support::face_off(&mut m, 20.0);
    m.fighters[0].form = 1;
    m.fighters[0].life = 400.0;
    enter(&mut m, side, 200);
    ticks(&mut m, 4);
    (m.fighters[0].life, m.fighters[1].life)
}

#[test]
fn shadow_steals_life_on_hit_and_ice_softens_the_hits_taken() {
    let (kept, _) = trade(None, 0);
    let (stolen, rival) = trade(Some(Aura::Shadow), 0);
    assert!(rival < 1000.0, "the punch must land");
    assert!(
        (stolen - kept - (1000.0 - rival) * 0.04).abs() < 0.1,
        "{kept} -> {stolen}"
    );
    assert!(trade(Some(Aura::Ice), 1).0 > trade(None, 1).0);
}
