use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{
    Match, Moon, OrdealEvent, PerilKind, Rite, BEAM_HALF, DULL_TICKS, ENGINE_STATE_BOSS_STUN,
    MOON_HITS,
};

const MIDDLE: usize = 1;

fn moonless() -> Match {
    ordeal_match(Rite::Moonless)
}

fn moon(m: &Match) -> &Moon {
    &m.ordeal.as_ref().unwrap().moon
}

fn mirror_x(m: &Match) -> f32 {
    moon(m).mirrors()[MIDDLE].x
}

fn hold(m: &mut Match, hero: f32, villain: f32, bits: u32) -> Vec<OrdealEvent> {
    m.ordeal.as_mut().unwrap().perils = Default::default();
    m.fighters[HERO].pos.x = hero;
    m.fighters[VILLAIN].pos.x = villain;
    m.tick(&[bits, 0]);
    storm_events(m)
}

fn until(m: &mut Match, hero: f32, villain: f32, x: f32, lit: bool) {
    for _ in 0..1500 {
        if moon(m).lights(x) == lit {
            return;
        }
        hold(m, hero, villain, 0);
    }
    panic!("the beams never came to {x}");
}

fn punch(m: &mut Match, hero: f32, villain: f32) -> Vec<OrdealEvent> {
    let mut events = vec![];
    for tick in 0..16 {
        let bits = if tick < 3 { k::X } else { 0 };
        events.extend(hold(m, hero, villain, bits));
    }
    events
}

fn opened(events: &[OrdealEvent]) -> bool {
    let open = |e: &OrdealEvent| matches!(e, OrdealEvent::Opened { .. });
    events.iter().any(open)
}

fn fired(events: &[OrdealEvent]) -> Option<f32> {
    events.iter().find_map(|e| match e {
        OrdealEvent::Fired { dir, .. } => Some(*dir),
        _ => None,
    })
}

#[test]
fn in_the_dark_every_blow_goes_through_the_shadow() {
    for (attr, shot) in [("NA", false), ("NT", false), ("HA", false), ("HP", true)] {
        let mut m = moonless();
        let x = m.fighters[VILLAIN].pos.x;
        until(&mut m, x - 40.0, x, x, false);
        assert_eq!(strike(&mut m, attr, shot), 0.0, "{attr}");
        let immune = |e: &OrdealEvent| matches!(e, OrdealEvent::Immune { .. });
        assert!(storm_events(&mut m).iter().any(immune));
    }
}

#[test]
fn a_moonbeam_makes_him_flesh_until_he_has_taken_his_share() {
    let mut m = moonless();
    let x = 300.0;
    until(&mut m, x - 40.0, x, x, false);
    until(&mut m, x - 40.0, x, x, true);
    hold(&mut m, x - 40.0, x, 0);
    for blow in 0..MOON_HITS {
        assert!(strike(&mut m, "SA", false) > 0.0, "blow {blow}");
        assert!(moon(&m).lights(x));
        m.fighters[VILLAIN].unhittable = 0;
        m.tick(&[0, 0]);
        m.fighters[VILLAIN].pos.x = x;
    }
    assert_eq!(strike(&mut m, "SA", false), 0.0, "he is slipping away");
    let events = run(&mut m, 30);
    let globe = |e: &OrdealEvent| matches!(e, OrdealEvent::Globe { .. });
    assert!(events.iter().any(globe));
}

#[test]
fn a_mirror_struck_under_a_moonbeam_nails_him_wherever_he_hides() {
    for side in [-900.0, 900.0] {
        let mut m = moonless();
        let x = mirror_x(&m);
        until(&mut m, x, x + side, x, true);
        let mut events = punch(&mut m, x, x + side);
        assert_eq!(fired(&events), Some(side.signum()));
        events.extend(run(&mut m, 40));
        assert!(opened(&events), "the light missed him at {side}");
        assert_eq!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
        assert!(strike(&mut m, "SA", false) > 0.0);
    }
}

#[test]
fn a_mirror_struck_in_the_dark_stays_silent_and_keeps_its_shine() {
    let mut m = moonless();
    let x = mirror_x(&m);
    until(&mut m, x, x + 700.0, x, false);
    assert_eq!(fired(&punch(&mut m, x, x + 700.0)), None);
    assert_eq!(moon(&m).mirrors()[MIDDLE].dull, 0);
}

#[test]
fn a_used_mirror_is_dull_for_a_while() {
    let mut m = moonless();
    let x = mirror_x(&m);
    until(&mut m, x, x + 700.0, x, true);
    punch(&mut m, x, x + 700.0);
    let dull = moon(&m).mirrors()[MIDDLE].dull;
    assert!(dull > 0 && dull < DULL_TICKS);
    assert!(moon(&m).lights(x), "the beam is still on it");
    assert_eq!(fired(&punch(&mut m, x, x + 700.0)), None);
}

#[test]
fn the_beams_walk_the_whole_map_and_never_leave_a_mirror_dark_for_long() {
    let mut m = moonless();
    let mut dark = [0; 3];
    for _ in 0..4000 {
        hold(&mut m, 600.0, 900.0, 0);
        let moon = moon(&m);
        assert!(moon
            .beams()
            .iter()
            .all(|b| b.x.abs() <= m.arena_half - BEAM_HALF + 2.0));
        for (wait, mirror) in dark.iter_mut().zip(moon.mirrors()) {
            *wait = if moon.lights(mirror.x) { 0 } else { *wait + 1 };
            assert!(*wait < 900, "15 seconds without light at {}", mirror.x);
        }
    }
    for rite in [Rite::Tempest, Rite::Deck] {
        assert!(ordeal_match(rite).ordeal.unwrap().moon.beams().is_empty());
    }
}

#[test]
fn the_claws_rise_where_the_player_stood() {
    let mut m = moonless();
    m.fighters[VILLAIN].pos.x = 1400.0;
    let mut spot = None;
    for _ in 0..4000 {
        m.fighters[HERO].pos.x = 200.0;
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        spot = run(&mut m, 1).iter().find_map(|e| match e {
            OrdealEvent::Warned {
                kind: PerilKind::Bolt,
                x,
            } => Some(*x),
            _ => None,
        });
        if spot.is_some() {
            break;
        }
    }
    assert!((spot.expect("no claw ever rose") - 200.0).abs() < 30.0);
}

#[test]
fn a_cpu_ally_turns_the_mirrors_on_him_again_and_again() {
    let (mut openings, mut mirrors) = (0, 0);
    for seed in 0..6 {
        let mut m = moonless();
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..4800 {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
            m.fighters[VILLAIN].life = m.fighters[VILLAIN].life.max(400.0);
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            let events = storm_events(&mut m);
            openings += usize::from(opened(&events));
            mirrors += usize::from(fired(&events).is_some());
        }
    }
    println!("{mirrors} mirrors turned and {openings} openings in 8 minutes of fight");
    assert!(openings >= 9, "{openings} openings");
}
