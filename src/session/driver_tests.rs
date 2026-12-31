use super::arena_tests::{flat_stage, kfm_def};
use super::{driver, pilot_bits, shortcut, Pilot, Session};
use crate::controls::Controls;
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;
use ume_engine::input::k;

const HERO: &str = "Hero";
const MATE: &str = "Mate";

fn named(name: &str) -> Arc<CharDef> {
    let mut def = kfm_def();
    def.display_name = name.to_string();
    Arc::new(def)
}

fn squad(tag: bool) -> Session {
    let foe = named("Foe");
    let teams = [vec![named(HERO), named(MATE)], vec![foe.clone(), foe]];
    let pilots = vec![
        Pilot::Human(0),
        Pilot::Cpu(Ai::new(4, 1)),
        Pilot::Cpu(Ai::new(4, 2)),
        Pilot::Cpu(Ai::new(4, 3)),
    ];
    Session::new(
        teams,
        flat_stage(),
        pilots,
        false,
        false,
        !tag,
        tag,
        false,
        [1.0, 1.0],
    )
}

fn press_slot(sess: &Session, c: &mut Controls, slot: usize) -> usize {
    let f = sess.commanded();
    shortcut::take_slots(c, 0, 0, &f.def.display_name, &f.def.commands, f.facing);
    shortcut::take_slots(
        c,
        0,
        k::SLOTS[slot],
        &f.def.display_name,
        &f.def.commands,
        f.facing,
    );
    c.touch.macro_q[0].len()
}

#[test]
fn tab_gives_the_player_the_moves_and_shortcuts_of_the_new_fighter() {
    let mut sess = squad(false);
    let mut c = Controls::new(false);
    c.shortcuts = Default::default();
    let command = sess.commanded().def.movelist[0].command.clone();
    assert_eq!(sess.commanded().def.display_name, HERO);
    sess.switch_control();
    assert_eq!(sess.commanded().def.display_name, MATE);
    c.shortcuts.assign(HERO, 0, &command);
    assert_eq!(
        press_slot(&sess, &mut c, 0),
        0,
        "a shortcut of the fighter left behind must not fire"
    );
    c.shortcuts.assign(MATE, 1, &command);
    assert!(
        press_slot(&sess, &mut c, 1) > 0,
        "the shortcut of the fighter in control must fire"
    );
    sess.switch_control();
    assert_eq!(sess.commanded().def.display_name, HERO);
}

#[test]
fn a_shortcut_still_playing_does_not_leak_into_the_next_fighter() {
    let mut c = Controls::new(false);
    driver::follow(&mut c, 0, 1);
    c.touch.macro_q[0].extend([k::D, k::R, k::X]);
    driver::follow(&mut c, 0, 1);
    assert_eq!(c.touch.macro_q[0].len(), 3);
    driver::follow(&mut c, 0, 3);
    assert!(c.touch.macro_q[0].is_empty());
}

#[test]
fn without_a_human_the_first_fighter_is_shown() {
    let mut sess = squad(false);
    sess.pilots[0] = Pilot::Cpu(Ai::new(4, 9));
    assert_eq!(sess.commanded().def.display_name, HERO);
}

#[test]
fn a_tag_partner_on_the_field_is_the_fighter_in_control() {
    let mut sess = squad(true);
    let roots = sess.m.root_indices();
    sess.m.fighters[roots[0]].ikemen.standby = true;
    sess.m.fighters[roots[2]].ikemen.standby = false;
    assert_eq!(sess.commanded().def.display_name, MATE);
}

#[test]
fn tagged_in_partner_keeps_human_control_and_inputs() {
    let mut bits = [0u32; 4];
    assert!(pilot_bits::write_slot(&mut bits, 2, k::L, true));
    assert!(!pilot_bits::write_slot(
        &mut bits,
        2,
        k::R | k::X | k::TAG,
        false
    ));
    assert_eq!(bits[2], k::L | k::PILOT);
    assert!(pilot_bits::write_slot(&mut bits, 1, k::R, false));
    assert_eq!(bits[1], k::R);
    assert!(pilot_bits::write_slot(&mut bits, 0, k::L, true));
    assert!(!pilot_bits::write_slot(&mut bits, 0, 0, false));
    assert_eq!(bits[0], k::L | k::PILOT);
}

#[test]
fn hero_and_boss_start_training_with_free_meter_but_the_boss_keeps_its_normal_override() {
    let mut boss = kfm_def();
    boss.boss = true;
    let boss = Arc::new(boss);
    let hero = named(HERO);
    let training = Session::new(
        [vec![hero.clone()], vec![boss.clone()]],
        flat_stage(),
        vec![
            Pilot::Human(0),
            Pilot::Dummy(super::dummy::DummyPlan::Stand),
        ],
        true,
        false,
        false,
        false,
        false,
        [1.0, 1.0],
    );
    for f in training.m.roots() {
        assert_eq!(
            f.power, f.power_max,
            "training starts every root at full meter"
        );
    }
    let normal = Session::new(
        [vec![hero], vec![boss]],
        flat_stage(),
        vec![Pilot::Human(0), Pilot::Cpu(Ai::new(4, 1))],
        false,
        false,
        false,
        false,
        false,
        [1.0, 1.0],
    );
    let boss_f = normal.m.roots().find(|f| f.side == 1).unwrap();
    assert_eq!(boss_f.power, 2000.0);
}

#[test]
fn watch_toggle_hands_p1_to_human_and_back_to_cpu() {
    let mut sess = Session::new(
        [vec![named(HERO)], vec![named(MATE)]],
        flat_stage(),
        vec![Pilot::Cpu(Ai::new(4, 11)), Pilot::Cpu(Ai::new(4, 77))],
        false,
        false,
        false,
        false,
        false,
        [1.0, 1.0],
    );
    assert!(sess.human_ids().is_empty());
    assert!(sess.toggle_watch_control(4));
    assert_eq!(sess.human_ids().len(), 1);
    let roots = sess.m.root_indices();
    let p1 = sess.m.fighters[roots[0]].id;
    assert_eq!(sess.human_ids(), vec![p1]);
    assert!(!sess.toggle_watch_control(4));
    assert!(sess.human_ids().is_empty());
    assert!(matches!(sess.pilots[0], Pilot::Cpu(_)));
}
