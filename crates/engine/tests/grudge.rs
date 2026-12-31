use crate::support;

use std::sync::Arc;
use support::mugen_char;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::{
    Event, GrudgeMoment, GrudgeRule, Match, Technique, ENGINE_STATE_GRUDGE, GRUDGE_WINDUP,
    TECHNIQUES,
};

const HERO: usize = 0;
const NEMESIS: usize = 1;

fn first(technique: Technique) -> u8 {
    TECHNIQUES.iter().position(|&t| t == technique).unwrap() as u8
}

fn walker() -> Arc<ume_engine::chardef::CharDef> {
    let mut hero = Arc::try_unwrap(mugen_char("hero", "")).ok().unwrap();
    hero.commands = [
        ("holdfwd", "/$F"),
        ("holdback", "/$B"),
        ("holdup", "/$U"),
        ("holddown", "/$D"),
    ]
    .iter()
    .map(|(name, keys)| parse_command(name, keys, 1, 1))
    .collect();
    Arc::new(hero)
}

fn duel(technique: Technique, level: u8) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(walker(), 0, 0, 1);
    m.add_player(mugen_char("nemesis", ""), 1, 0, 2);
    m.bear_grudge(NEMESIS, GrudgeRule::new(first(technique), level));
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

fn until(m: &mut Match, moment: GrudgeMoment, hero: impl Fn(&Match) -> u32) -> Option<Technique> {
    for _ in 0..900 {
        m.events.clear();
        let bits = hero(m);
        m.tick(&[bits, 0]);
        let told = m.events.iter().find_map(|e| match e {
            Event::Grudge {
                technique,
                moment: now,
                ..
            } if *now == moment => Some(*technique),
            _ => None,
        });
        if told.is_some() {
            return told;
        }
    }
    None
}

fn still(_: &Match) -> u32 {
    0
}

fn life_after(m: &mut Match, ticks: usize, hero: impl Fn(&Match) -> u32) -> f32 {
    for _ in 0..ticks {
        let bits = hero(m);
        m.tick(&[bits, 0]);
    }
    m.fighters[HERO].life / m.fighters[HERO].life_max
}

#[test]
fn each_level_makes_the_nemesis_tougher_and_teaches_one_more_technique() {
    let rules: Vec<GrudgeRule> = (1..=5).map(|level| GrudgeRule::new(2, level)).collect();
    assert!(rules
        .windows(2)
        .all(|pair| pair[1].attack() > pair[0].attack() && pair[1].life() > pair[0].life()));
    assert_eq!(
        rules.iter().map(GrudgeRule::known).collect::<Vec<_>>(),
        [1, 2, 3, 4, 4]
    );
    assert_eq!(rules[0].technique(0), TECHNIQUES[2]);
    assert_eq!(GrudgeRule::new(9, 99), GrudgeRule { first: 1, level: 5 });
}

#[test]
fn the_wave_hits_who_stands_and_misses_who_jumps() {
    let mut standing = duel(Technique::Wave, 1);
    assert_eq!(
        until(&mut standing, GrudgeMoment::Loosed, still),
        Some(Technique::Wave)
    );
    let hurt = life_after(&mut standing, 90, still);
    assert!(hurt < 1.0 && hurt > 0.85, "{hurt}");

    let mut jumping = duel(Technique::Wave, 1);
    until(&mut jumping, GrudgeMoment::Loosed, still);
    let near = |m: &Match| {
        m.objects
            .dangers
            .first()
            .is_some_and(|d| (d.x - m.fighters[HERO].pos.x).abs() < 70.0)
    };
    assert_eq!(
        life_after(&mut jumping, 90, |m| if near(m) { k::U } else { 0 }),
        1.0
    );
}

#[test]
fn the_rain_falls_where_the_hero_was() {
    let mut standing = duel(Technique::Rain, 1);
    assert_eq!(
        until(&mut standing, GrudgeMoment::Loosed, still),
        Some(Technique::Rain)
    );
    assert!(life_after(&mut standing, 120, still) < 1.0);

    let mut walking = duel(Technique::Rain, 1);
    until(&mut walking, GrudgeMoment::Loosed, still);
    assert_eq!(life_after(&mut walking, 120, |_| k::L), 1.0);
}

#[test]
fn the_shadow_step_appears_behind_the_hero() {
    let mut m = duel(Technique::ShadowStep, 1);
    let facing = m.fighters[HERO].facing;
    assert_eq!(
        until(&mut m, GrudgeMoment::Loosed, still),
        Some(Technique::ShadowStep)
    );
    let gap = m.fighters[NEMESIS].pos.x - m.fighters[HERO].pos.x;
    assert!(gap * facing < 0.0 && gap.abs() < 60.0, "{gap}");
}

#[test]
fn the_last_breath_heals_once_and_only_when_nearly_beaten() {
    let mut m = duel(Technique::LastBreath, 1);
    assert_eq!(until(&mut m, GrudgeMoment::Winding, still), None);
    m.fighters[NEMESIS].life = m.fighters[NEMESIS].life_max * 0.2;
    let before = m.fighters[NEMESIS].life;
    assert_eq!(
        until(&mut m, GrudgeMoment::Loosed, still),
        Some(Technique::LastBreath)
    );
    assert!(m.fighters[NEMESIS].life > before * 1.8);
    m.fighters[NEMESIS].life = before;
    assert_eq!(until(&mut m, GrudgeMoment::Winding, still), None);
}

#[test]
fn a_hit_during_the_windup_breaks_the_technique() {
    let mut m = duel(Technique::Wave, 3);
    assert!(until(&mut m, GrudgeMoment::Winding, still).is_some());
    assert_eq!(m.fighters[NEMESIS].state_no, ENGINE_STATE_GRUDGE);
    let own = m.fighters[NEMESIS].def.clone();
    m.change_state(NEMESIS, 5000, own);
    assert!(until(&mut m, GrudgeMoment::Broken, still).is_some());
    assert!(m.objects.dangers.is_empty());
    for _ in 0..GRUDGE_WINDUP {
        m.tick(&[0, 0]);
    }
    assert!(m.objects.dangers.is_empty() && m.grudge.is_some_and(|g| g.winding.is_none()));
}

#[test]
fn an_interrupted_last_breath_is_lost_for_good() {
    let mut m = duel(Technique::LastBreath, 1);
    m.fighters[NEMESIS].life = m.fighters[NEMESIS].life_max * 0.2;
    assert_eq!(
        until(&mut m, GrudgeMoment::Winding, still),
        Some(Technique::LastBreath)
    );
    let own = m.fighters[NEMESIS].def.clone();
    m.change_state(NEMESIS, 5000, own);
    assert!(until(&mut m, GrudgeMoment::Broken, still).is_some());
    assert_eq!(until(&mut m, GrudgeMoment::Winding, still), None);
}

#[test]
fn a_technique_never_knocks_out_nor_hurts_its_own_side() {
    let mut m = duel(Technique::Wave, 5);
    m.fighters[HERO].life = 2.0;
    let own = m.fighters[NEMESIS].life;
    for _ in 0..1500 {
        m.tick(&[0, 0]);
    }
    assert!(m.fighters[HERO].alive && m.fighters[HERO].life >= 1.0);
    assert_eq!(m.fighters[NEMESIS].life, own);
}

#[test]
fn the_same_seed_and_inputs_replay_the_same_grudge() {
    let play = || {
        let mut m = duel(Technique::ShadowStep, 4);
        for tick in 0..1200u32 {
            m.tick(&[if tick % 90 < 20 { k::R } else { 0 }, 0]);
        }
        m.fighters
            .iter()
            .map(|f| (f.pos.x.to_bits(), f.life.to_bits(), f.state_no))
            .collect::<Vec<_>>()
    };
    assert_eq!(play(), play());
}
