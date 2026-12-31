use crate::support::fighters::{compiled, native as load};
use std::sync::Arc;
use ume_engine::chardef::FormInfo;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::form_wheel::{Choice, Reach, LATCH_TICKS, TAP_TICKS};
use ume_engine::input::k::*;
use ume_engine::matchs::{Match, ENGINE_STATE_AWAKENING};
use ume_engine::potential::PotentialLevel;
use ume_native::compile_native;

fn form(name: &str, cost: f32) -> FormInfo {
    FormInfo {
        name: name.into(),
        cost,
        attack: 1.2,
        defense: 1.1,
        target: None,
        target_form: 0,
        look: None,
    }
}

fn duel(costs: &[f32]) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    let mut def = compile_native(&load("kaito"), 1, false);
    def.forms = costs
        .iter()
        .enumerate()
        .map(|(index, &cost)| form(&format!("Form {}", index + 1), cost))
        .collect();
    if costs.is_empty() {
        def.anims.remove(&196);
    }
    m.add_player(Arc::new(def), 0, 0, 1);
    m.add_player(compiled("shion"), 1, 0, 1);
    m.start_round();
    for _ in 0..140 {
        m.tick(&[PILOT, 0]);
    }
    m
}

fn hold(m: &mut Match, bits: u32, ticks: i32) {
    for _ in 0..ticks {
        m.tick(&[bits | PILOT, 0]);
    }
}

#[test]
fn holding_t_opens_the_wheel_and_releasing_confirms_the_strongest_form_the_energy_buys() {
    let mut m = duel(&[500.0, 700.0, 900.0]);
    m.fighters[0].power = 1300.0;
    hold(&mut m, T, TAP_TICKS + 6);
    let f = &m.fighters[0];
    assert!(f.wheel.open && f.form == 0, "holding only shows the wheel");
    assert_eq!(f.wheel_slots(), 4);
    let reaches: Vec<Reach> = (0..4)
        .map(|slot| f.wheel_option(slot).unwrap().reach)
        .collect();
    assert_eq!(
        reaches,
        [
            Reach::Current,
            Reach::Ready,
            Reach::Ready,
            Reach::Missing(2100.0 - f.power)
        ]
    );
    assert_eq!(f.wheel.pick, 2);
    hold(&mut m, 0, 2);
    let f = &m.fighters[0];
    assert_eq!((f.form, f.state_no), (2, ENGINE_STATE_AWAKENING));
    assert!(
        (100.0..140.0).contains(&f.power),
        "jumping to form 2 pays both steps ({})",
        f.power
    );
}

#[test]
fn a_direction_chooses_and_the_fighter_does_not_walk_meanwhile() {
    let mut m = duel(&[500.0, 500.0, 500.0]);
    m.fighters[0].power = 3000.0;
    let from = m.fighters[0].pos.x;
    hold(&mut m, T | L, 30);
    assert_eq!(m.fighters[0].wheel.pick, 1);
    assert!(
        (m.fighters[0].pos.x - from).abs() < 0.01,
        "the stick only aims while the wheel is open"
    );
    hold(&mut m, L, 2);
    assert_eq!(m.fighters[0].form, 1);
    assert!((m.fighters[0].power - 2500.0).abs() < 10.0);
}

#[test]
fn a_tap_leaves_the_wheel_open_and_an_attack_confirms_without_attacking() {
    let mut m = duel(&[500.0, 500.0, 500.0]);
    m.fighters[0].power = 3000.0;
    hold(&mut m, T, 3);
    hold(&mut m, 0, 20);
    assert!(m.fighters[0].wheel.open && m.fighters[0].wheel.latched);
    hold(&mut m, U, 3);
    hold(&mut m, 0, 3);
    hold(&mut m, X, 2);
    let f = &m.fighters[0];
    assert_eq!((f.form, f.state_no), (2, ENGINE_STATE_AWAKENING));
    hold(&mut m, X, 200);
    assert_ne!(
        m.fighters[0].move_type, 'A',
        "the held button that confirmed never becomes a punch"
    );
}

#[test]
fn a_form_without_energy_is_refused_and_costs_nothing() {
    let mut m = duel(&[500.0, 500.0, 500.0]);
    m.fighters[0].power = 600.0;
    hold(&mut m, T | R, 20);
    assert_eq!(m.fighters[0].wheel.pick, 3);
    hold(&mut m, 0, 3);
    let f = &m.fighters[0];
    assert!(f.form == 0 && f.wheel.denied > 0 && f.power >= 600.0);
}

#[test]
fn a_lower_form_and_the_base_are_free() {
    let mut m = duel(&[500.0, 500.0, 500.0]);
    let base = (m.fighters[0].attack_mul, m.fighters[0].defence_mul);
    m.fighters[0].power = 1500.0;
    hold(&mut m, T | R, 20);
    hold(&mut m, 0, 200);
    assert_eq!(m.fighters[0].form, 3);
    let left = m.fighters[0].power;
    hold(&mut m, T | L, 20);
    hold(&mut m, 0, 60);
    assert_eq!(m.fighters[0].form, 1);
    assert!(
        (m.fighters[0].attack_mul / base.0 - 1.3).abs() < 1e-3,
        "form 1 keeps its own strength ({})",
        m.fighters[0].attack_mul
    );
    hold(&mut m, T | D, 20);
    hold(&mut m, 0, 10);
    let f = &m.fighters[0];
    assert!(f.form == 0 && f.power >= left);
    assert!((f.attack_mul - base.0).abs() < 1e-3 && (f.defence_mul - base.1).abs() < 1e-3);
}

#[test]
fn a_fighter_without_forms_chooses_between_potential_and_fury() {
    let mut m = duel(&[]);
    let max = m.fighters[0].power_max;
    m.fighters[0].power = max;
    assert_eq!(m.fighters[0].wheel_slots(), 3);
    assert_eq!(
        m.fighters[0].wheel_option(1).unwrap().choice,
        Choice::Potential
    );
    assert_eq!(m.fighters[0].wheel_option(2).unwrap().reach, Reach::Locked);
    hold(&mut m, T, 20);
    hold(&mut m, 0, 2);
    assert_eq!(m.fighters[0].potential.level, PotentialLevel::Potential);
    m.fighters[0].power = max;
    hold(&mut m, T | R, 20);
    hold(&mut m, 0, 2);
    assert_eq!(m.fighters[0].potential.level, PotentialLevel::Fury);
}

#[test]
fn the_wheel_closes_alone_and_a_hit_closes_it() {
    let mut m = duel(&[500.0]);
    m.fighters[0].power = 3000.0;
    hold(&mut m, T, 3);
    hold(&mut m, 0, LATCH_TICKS + 4);
    assert!(!m.fighters[0].wheel.open && m.fighters[0].form == 0);
    hold(&mut m, T, 3);
    assert!(m.fighters[0].wheel.open);
    m.fighters[0].move_type = 'H';
    hold(&mut m, T, 1);
    assert!(!m.fighters[0].wheel.open);
}

#[test]
fn a_choice_made_in_the_air_waits_for_the_ground() {
    let mut m = duel(&[500.0]);
    m.fighters[0].power = 3000.0;
    hold(&mut m, U, 12);
    assert_eq!(m.fighters[0].state_type, 'A');
    hold(&mut m, T, 24);
    hold(&mut m, 0, 45);
    assert_eq!(m.fighters[0].form, 1);
}

#[test]
fn a_cpu_still_transforms_directly() {
    let mut m = duel(&[500.0, 500.0]);
    m.fighters[0].power = 3000.0;
    for _ in 0..3 {
        m.tick(&[T, 0]);
    }
    assert!(m.fighters[0].form == 1 && !m.fighters[0].wheel.open);
}

#[test]
fn the_wheel_opens_while_he_charges_ki() {
    let mut m = duel(&[500.0]);
    m.fighters[0].power = 900.0;
    hold(&mut m, S, 30);
    assert!(!m.fighters[0].ctrl, "he is charging");
    hold(&mut m, S | T, 20);
    assert!(m.fighters[0].wheel.open);
    hold(&mut m, S, 40);
    assert_eq!(m.fighters[0].form, 1);
}
