use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{
    Match, OrdealEvent, PerilKind, Rite, ENGINE_STATE_BOSS_STUN, FUSE_TICKS, GUN_STEP, RELOAD_TICKS,
};

const GUN: usize = 3;

fn deck() -> Match {
    let mut m = ordeal_match(Rite::Deck);
    m.fighters[HERO].pos.x = gun_x(&m);
    m.fighters[VILLAIN].pos.x = gun_x(&m) + 300.0;
    m
}

fn gun_x(m: &Match) -> f32 {
    m.ordeal.as_ref().unwrap().battery.guns()[GUN].x
}

fn punch(m: &mut Match, side: usize) -> Vec<OrdealEvent> {
    let mut bits = [0, 0];
    bits[side] = k::X;
    for _ in 0..3 {
        m.tick(&bits);
    }
    for _ in 0..12 {
        m.tick(&[0, 0]);
    }
    storm_events(m)
}

fn lit(events: &[OrdealEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, OrdealEvent::Lit { .. }))
        .count()
}

fn opened(events: &[OrdealEvent]) -> bool {
    events
        .iter()
        .any(|e| matches!(e, OrdealEvent::Opened { .. }))
}

#[test]
fn blows_and_magic_pass_through_the_captain_of_the_deep() {
    for (attr, shot) in [("NA", false), ("NT", false), ("HA", false), ("HP", true)] {
        let mut m = deck();
        assert_eq!(strike(&mut m, attr, shot), 0.0, "{attr}");
        assert!(storm_events(&mut m)
            .iter()
            .any(|e| matches!(e, OrdealEvent::Immune { .. })));
    }
}

#[test]
fn the_guns_stand_along_the_whole_deck_and_only_there() {
    let m = deck();
    let guns = m.ordeal.as_ref().unwrap().battery.guns();
    assert!(guns.iter().all(|gun| gun.x.abs() < m.arena_half));
    assert!(guns
        .windows(2)
        .all(|pair| (pair[1].x - pair[0].x - GUN_STEP).abs() < 0.1));
    for rite in [Rite::Tempest, Rite::Caldera] {
        assert!(ordeal_match(rite).ordeal.unwrap().battery.guns().is_empty());
    }
}

#[test]
fn a_blow_beside_a_gun_fires_it_at_the_villain_and_opens_him() {
    for side in [-300.0, 300.0] {
        let mut m = deck();
        m.fighters[VILLAIN].pos.x = gun_x(&m) + side;
        assert_eq!(lit(&punch(&mut m, HERO)), 1);
        let events = run(&mut m, FUSE_TICKS + 30);
        assert!(events
            .iter()
            .any(|e| matches!(e, OrdealEvent::Fired { dir, .. } if *dir == side.signum())));
        assert!(opened(&events), "the ball missed him at {side}");
        assert_eq!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
        assert!(strike(&mut m, "SA", false) > 0.0);
    }
}

#[test]
fn a_ball_flies_under_a_villain_who_jumps_over_it() {
    let mut m = deck();
    punch(&mut m, HERO);
    let mut events = vec![];
    for _ in 0..FUSE_TICKS + 40 {
        m.fighters[VILLAIN].pos.y = -200.0;
        events.extend(run(&mut m, 1));
    }
    assert!(!opened(&events));
}

#[test]
fn a_fired_gun_needs_time_to_load_again() {
    let mut m = deck();
    punch(&mut m, HERO);
    run(&mut m, FUSE_TICKS + 30);
    m.fighters[HERO].pos.x = gun_x(&m);
    assert_eq!(lit(&punch(&mut m, HERO)), 0);
    let gun = m.ordeal.as_ref().unwrap().battery.guns()[GUN];
    assert!(!gun.ready() && gun.reload < RELOAD_TICKS);
}

#[test]
fn neither_a_blow_far_from_the_guns_nor_the_villain_himself_lights_one() {
    let mut m = deck();
    m.fighters[HERO].pos.x = gun_x(&m) + GUN_STEP / 2.0;
    assert_eq!(lit(&punch(&mut m, HERO)), 0);
    m.fighters[VILLAIN].pos.x = gun_x(&m);
    assert_eq!(lit(&punch(&mut m, VILLAIN)), 0);
}

#[test]
fn the_kraken_strikes_where_the_player_stood_and_a_step_aside_is_enough() {
    let mut m = deck();
    m.fighters[VILLAIN].pos.x = 1200.0;
    let mut spot = None;
    for _ in 0..1500 {
        m.tick(&[0, 0]);
        let ordeal = m.ordeal.as_ref().unwrap();
        spot = ordeal
            .live_perils()
            .find(|peril| peril.kind == PerilKind::Bolt)
            .map(|peril| (peril.x, peril.nature.half));
        if spot.is_some() {
            break;
        }
    }
    let (x, half) = spot.expect("no arm ever rose");
    assert!((x - m.fighters[HERO].pos.x).abs() < 1.0);
    m.fighters[HERO].pos.x = x - half - 6.0;
    m.fighters[HERO].life = m.fighters[HERO].life_max;
    let mut untouched = true;
    while m
        .ordeal
        .as_ref()
        .unwrap()
        .live_perils()
        .any(|peril| (peril.x - x).abs() < 1.0)
    {
        m.fighters[HERO].pos.x = x - half - 6.0;
        untouched &= !run(&mut m, 1).iter().any(|e| {
            matches!(e, OrdealEvent::Struck { kind: PerilKind::Bolt, x: at, .. } if (at - x).abs() < half)
        });
    }
    assert!(untouched);
}

#[test]
fn a_cpu_ally_finds_the_guns_and_hits_with_them() {
    let (mut openings, mut fired) = (0, 0);
    for seed in 0..6 {
        let mut m = ordeal_match(Rite::Deck);
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..3600 {
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            for e in storm_events(&mut m) {
                match e {
                    OrdealEvent::Fired { .. } => fired += 1,
                    OrdealEvent::Opened { .. } => openings += 1,
                    _ => {}
                }
            }
        }
    }
    println!("{openings} openings in {fired} shots");
    assert!(
        openings >= 12 && openings * 2 >= fired,
        "{openings} openings in {fired} shots"
    );
}
