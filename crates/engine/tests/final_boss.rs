use crate::support;

use std::sync::Arc;
use support::mugen_char;
use ume_engine::chardef::{CharDef, FormInfo};
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{Event, Match, FURY_GAIN};

const HERO: usize = 0;
const BOSS: usize = 1;

fn duel(final_boss: bool) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(villain(), 1, 0, 2);
    m.final_boss = final_boss;
    m
}

fn villain() -> Arc<CharDef> {
    let mut def = Arc::into_inner(mugen_char("boss", "")).unwrap();
    def.forms = ["Unsealed", "Ascended"].map(|name| FormInfo { name: name.into(), cost: 1000.0, attack: 1.3, defense: 1.25, target: None, target_form: 0, look: None }).into();
    Arc::new(def)
}

fn form_after_losing_a_round(m: &mut Match) -> u8 {
    open_round(m, 1);
    m.wins = [1, 0];
    open_round(m, 2);
    for _ in 0..120 { m.tick(&[0, 0]); }
    m.fighters[BOSS].form
}

fn open_round(m: &mut Match, round: i32) -> usize {
    m.round_no = round;
    m.start_round();
    let mut warnings = 0;
    while m.round_state != 2 {
        m.events.clear();
        m.tick(&[0, 0]);
        warnings += m.events.iter().filter(|e| matches!(e, Event::BossPhase { .. })).count();
    }
    warnings
}

fn damage(m: &mut Match, attacker: usize, victim: usize) -> f32 {
    let strike = HitDefData { damage: 100.0, hitflag: "MAFD".into(), attr_state: "S".into(), ..Default::default() };
    let before = m.fighters[victim].life;
    m.apply_hit(attacker, victim, &strike, (0.0, -50.0), None);
    before - m.fighters[victim].life
}

#[test]
fn the_final_boss_hits_harder_and_resists_more_from_the_second_round_on() {
    let mut m = duel(true);
    assert_eq!(open_round(&mut m, 1), 0);
    let (dealt, taken) = (damage(&mut m, BOSS, HERO), damage(&mut m, HERO, BOSS));
    for round in [2, 3] {
        assert_eq!(open_round(&mut m, round), 1, "round {round} warns the player once");
        assert_eq!(m.fighters[BOSS].power, m.fighters[BOSS].power_max);
        assert_eq!(damage(&mut m, BOSS, HERO), (dealt * FURY_GAIN).round());
        assert_eq!(damage(&mut m, HERO, BOSS), (taken / FURY_GAIN).round());
    }
}

#[test]
fn restarting_the_fight_calms_the_boss_down() {
    let mut m = duel(true);
    open_round(&mut m, 1);
    let dealt = damage(&mut m, BOSS, HERO);
    open_round(&mut m, 2);
    open_round(&mut m, 1);
    assert_eq!(damage(&mut m, BOSS, HERO), dealt);
}

#[test]
fn an_ordinary_rival_is_the_same_in_every_round() {
    let mut m = duel(false);
    open_round(&mut m, 1);
    let dealt = damage(&mut m, BOSS, HERO);
    assert_eq!(open_round(&mut m, 2), 0);
    assert_eq!(damage(&mut m, BOSS, HERO), dealt);
}

#[test]
fn a_final_boss_that_lost_a_round_transforms_in_the_next_one() {
    assert_eq!(form_after_losing_a_round(&mut duel(true)), 1);
}

#[test]
fn an_ordinary_rival_that_lost_a_round_does_not_transform() {
    assert_eq!(form_after_losing_a_round(&mut duel(false)), 0);
}

#[test]
fn a_later_phase_opens_every_round_in_its_form_and_leaves_the_player_alone() {
    let mut m = duel(true);
    m.open_every_round_in_form(2);
    for round in [1, 2] {
        open_round(&mut m, round);
        assert_eq!((m.fighters[HERO].form, m.fighters[BOSS].form), (0, 2), "round {round}");
    }
}
