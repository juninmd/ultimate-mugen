use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::InputSource;
use ume_engine::matchs::{
    Match, OrdealEvent, PerilKind, Rite, CRACK_TICKS, ENGINE_STATE_BOSS_STUN, VENT_STEP,
};

fn caldera() -> Match {
    ordeal_match(Rite::Caldera)
}

fn wait_for_a_vent(m: &mut Match) -> f32 {
    for _ in 0..900 {
        m.tick(&[0, 0]);
        let vent = m
            .ordeal
            .as_ref()
            .unwrap()
            .live_perils()
            .find(|peril| peril.kind == PerilKind::Bolt && peril.warn > 0)
            .map(|peril| peril.x);
        if let Some(x) = vent {
            return x;
        }
    }
    panic!("no vent ever woke");
}

fn cracked() -> Match {
    let mut m = caldera();
    crack(&mut m);
    m
}

fn crack(m: &mut Match) {
    let vent = wait_for_a_vent(m);
    m.fighters[HERO].pos.x = vent - 200.0;
    m.fighters[VILLAIN].pos.x = vent;
    let events = run(m, 90);
    assert!(events
        .iter()
        .any(|e| matches!(e, OrdealEvent::Opened { .. })));
}

fn beat_until_he_recovers(m: &mut Match) {
    for _ in 0..CRACK_TICKS {
        if m.ordeal.as_ref().unwrap().crack == 0 {
            break;
        }
        strike(m, "HA", false);
        m.tick(&[0, 0]);
    }
}

#[test]
fn nothing_hurts_the_magma_skin_while_it_is_whole() {
    for (attr, shot) in [
        ("NA", false),
        ("NT", false),
        ("SA", false),
        ("HA", false),
        ("NP", true),
        ("HP", true),
    ] {
        let mut m = caldera();
        assert_eq!(
            strike(&mut m, attr, shot),
            0.0,
            "{attr}, projectile: {shot}"
        );
        assert_ne!(m.fighters[VILLAIN].move_type, 'H', "{attr}");
        assert!(storm_events(&mut m)
            .iter()
            .any(|e| matches!(e, OrdealEvent::Immune { .. })));
    }
}

#[test]
fn a_vent_always_opens_at_a_fixed_spot_beside_the_player() {
    let mut m = caldera();
    m.fighters[HERO].pos.x = 700.0;
    m.fighters[VILLAIN].pos.x = -700.0;
    let vent = wait_for_a_vent(&mut m);
    assert!((vent - m.fighters[HERO].pos.x).abs() <= VENT_STEP / 2.0);
    assert!((vent / VENT_STEP).fract().abs() < 0.01);
}

#[test]
fn no_vent_opens_against_the_edge_where_nobody_can_stand_on_both_sides() {
    let mut m = caldera();
    m.fighters[HERO].pos.x = m.arena_half;
    assert!(wait_for_a_vent(&mut m) <= m.arena_half - VENT_STEP + 0.1);
}

#[test]
fn a_geyser_under_the_villain_cracks_the_skin_and_then_everything_hurts() {
    for (attr, shot) in [("NA", false), ("SA", false), ("HP", true)] {
        let mut m = cracked();
        let after_the_burst = m.fighters[VILLAIN].life;
        assert!(after_the_burst < m.fighters[VILLAIN].life_max);
        assert_eq!(
            m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN,
            "he staggers"
        );
        assert!(strike(&mut m, attr, shot) > 0.0, "{attr}");
    }
}

#[test]
fn one_opening_never_costs_more_than_a_life_bar() {
    let mut m = cracked();
    let bar = m.fighters[VILLAIN].life_max / 5.0;
    beat_until_he_recovers(&mut m);
    let lost = m.fighters[VILLAIN].life_max - m.fighters[VILLAIN].life;
    assert!((lost - bar).abs() < 1.0, "lost {lost}, a bar is {bar}");
    assert_eq!(strike(&mut m, "HA", false), 0.0, "the skin is whole again");
}

#[test]
fn a_wasted_opening_closes_with_a_shock_that_sends_the_player_away() {
    let mut m = cracked();
    let events = run(&mut m, CRACK_TICKS + 30);
    assert!(events
        .iter()
        .any(|e| matches!(e, OrdealEvent::Globe { .. })));
    assert_eq!(m.ordeal.as_ref().unwrap().crack, 0);
    assert_ne!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
}

#[test]
fn the_geyser_burns_the_player_who_stays_on_it() {
    let mut m = caldera();
    m.fighters[VILLAIN].pos.x = 900.0;
    let vent = wait_for_a_vent(&mut m);
    m.fighters[HERO].pos.x = vent;
    let before = m.fighters[HERO].life;
    let events = run(&mut m, 120);
    assert!(events.iter().any(|e| matches!(
        e,
        OrdealEvent::Struck {
            kind: PerilKind::Bolt,
            ..
        }
    )));
    assert!(m.fighters[HERO].life < before);
}

#[test]
fn five_well_spent_openings_finish_him() {
    let mut m = caldera();
    for opening in 1..=5 {
        assert!(m.fighters[VILLAIN].alive, "gone before opening {opening}");
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        crack(&mut m);
        beat_until_he_recovers(&mut m);
    }
    assert!(m.fighters[VILLAIN].life <= 0.0);
}

#[test]
fn a_cpu_ally_lures_the_villain_onto_the_vents() {
    let (mut openings, mut volleys) = (0, 0);
    for seed in 0..6 {
        let mut m = caldera();
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..3600 {
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            for e in storm_events(&mut m) {
                match e {
                    OrdealEvent::Warned {
                        kind: PerilKind::Bolt,
                        ..
                    } => volleys += 1,
                    OrdealEvent::Opened { .. } => openings += 1,
                    _ => {}
                }
            }
        }
    }
    println!("{openings} openings in {volleys} geysers");
    assert!(
        openings * 3 >= volleys,
        "{openings} openings in {volleys} geysers"
    );
}
