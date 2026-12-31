use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{Bloom, Match, OrdealEvent, Rite, EYE_HALF, TREE_REST, VEIL};

const MIDDLE: usize = 1;

fn storm() -> Match {
    let mut m = ordeal_match(Rite::Bloom);
    m.fighters[HERO].pos.x = -40.0;
    m.fighters[VILLAIN].pos.x = 40.0;
    m
}

fn bloom(m: &Match) -> &Bloom {
    &m.ordeal.as_ref().unwrap().bloom
}

fn eye(m: &Match) -> f32 {
    bloom(m).eye.unwrap().x
}

fn hold_eye(m: &mut Match, x: f32) {
    let ordeal = m.ordeal.as_mut().unwrap();
    ordeal.perils = Default::default();
    let eye = ordeal.bloom.eye.as_mut().unwrap();
    (eye.x, eye.goal) = (x, x);
}

fn stand(m: &mut Match, hero: f32, villain: f32) {
    m.fighters[HERO].pos.x = hero;
    m.fighters[VILLAIN].pos.x = villain;
}

fn has(events: &[OrdealEvent], wanted: fn(&OrdealEvent) -> bool) -> bool {
    events.iter().any(wanted)
}

#[test]
fn petals_stop_every_blow_while_the_storm_feeds_them() {
    let mut m = storm();
    for (attr, shot) in [("NA", false), ("NT", false), ("HA", false), ("HP", true)] {
        hold_eye(&mut m, 700.0);
        assert_eq!(strike(&mut m, attr, shot), 0.0, "{attr}");
        run(&mut m, 12);
    }
    assert_eq!(bloom(&m).veil, VEIL, "blows in the storm strip nothing");
}

#[test]
fn blows_inside_the_eye_strip_the_petals_until_he_opens() {
    let mut m = storm();
    let mut blows = 0;
    while m.ordeal.as_ref().unwrap().crack == 0 {
        hold_eye(&mut m, 0.0);
        stand(&mut m, -40.0, 40.0);
        assert_eq!(strike(&mut m, "NA", false), 0.0);
        blows += 1;
        assert!(blows < 12, "the petals never ran out");
        run(&mut m, 12);
    }
    assert!((4..=8).contains(&blows), "{blows} blows");
    assert!(strike(&mut m, "SA", false) > 0.0);
}

#[test]
fn the_calm_alone_wears_the_petals_and_the_storm_gives_them_back() {
    let mut m = storm();
    for _ in 0..100 {
        hold_eye(&mut m, 0.0);
        stand(&mut m, -90.0, 40.0);
        run(&mut m, 1);
    }
    let worn = bloom(&m).veil;
    assert!(worn < VEIL - 80, "{worn}");
    for _ in 0..90 {
        hold_eye(&mut m, 0.0);
        stand(&mut m, -90.0, 600.0);
        run(&mut m, 1);
    }
    assert!(bloom(&m).veil > worn + 20);
}

#[test]
fn whoever_stays_out_of_the_eye_is_flayed_but_never_killed() {
    let mut m = storm();
    let life = m.fighters[HERO].life;
    for _ in 0..120 {
        hold_eye(&mut m, 0.0);
        stand(&mut m, 60.0, 500.0);
        run(&mut m, 1);
    }
    assert_eq!(m.fighters[HERO].life, life, "the eye shelters");
    let mut events = vec![];
    for _ in 0..120 {
        hold_eye(&mut m, 0.0);
        stand(&mut m, EYE_HALF + 80.0, 900.0);
        events.extend(run(&mut m, 1));
    }
    let lost = (life - m.fighters[HERO].life) / m.fighters[HERO].life_max;
    assert!((0.015..0.035).contains(&lost), "{lost}");
    assert!(has(&events, |e| matches!(e, OrdealEvent::Flayed { .. })));
    m.fighters[HERO].life = 2.0;
    for _ in 0..240 {
        hold_eye(&mut m, 0.0);
        stand(&mut m, 400.0, 900.0);
        run(&mut m, 1);
    }
    assert!(m.fighters[HERO].alive && m.fighters[HERO].life >= 1.0);
}

#[test]
fn a_struck_tree_calls_the_eye_and_then_stands_bare() {
    let mut m = storm();
    let tree = bloom(&m).trees()[MIDDLE].x;
    hold_eye(&mut m, tree + 600.0);
    stand(&mut m, tree, tree + 800.0);
    let mut events = vec![];
    for tick in 0..20 {
        m.ordeal.as_mut().unwrap().perils = Default::default();
        m.tick(&[if tick < 3 { k::X } else { 0 }, 0]);
        events.extend(storm_events(&mut m));
    }
    assert!(has(&events, |e| matches!(e, OrdealEvent::Shaken { .. })));
    assert!(bloom(&m).trees()[MIDDLE].rest > TREE_REST - 25);
    run(&mut m, 120);
    assert!(
        (eye(&m) - tree).abs() < 1.0,
        "the eye stands at {}",
        eye(&m)
    );
}

#[test]
fn the_eye_wanders_inside_the_map_and_only_in_this_rite() {
    let mut m = storm();
    let (mut low, mut high) = (0.0f32, 0.0f32);
    for _ in 0..60 * 120 {
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        run(&mut m, 1);
        (low, high) = (low.min(eye(&m)), high.max(eye(&m)));
    }
    assert!(low > EYE_HALF - m.arena_half && high < m.arena_half - EYE_HALF);
    assert!(high - low > 250.0, "it only covered {}", high - low);
    let other = ordeal_match(Rite::Deck);
    assert!(bloom(&other).trees().is_empty() && bloom(&other).calm_at(9000.0));
}

#[test]
fn a_cpu_ally_brings_the_eye_and_opens_him_again_and_again() {
    let (mut openings, mut shaken) = (0, 0);
    for seed in 0..6 {
        let mut m = storm();
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..4800 {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
            m.fighters[VILLAIN].life = m.fighters[VILLAIN].life.max(400.0);
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            let events = storm_events(&mut m);
            openings += usize::from(has(&events, |e| matches!(e, OrdealEvent::Opened { .. })));
            shaken += usize::from(has(&events, |e| matches!(e, OrdealEvent::Shaken { .. })));
        }
    }
    println!("{shaken} trees and {openings} openings in 8 minutes of fight");
    assert!(
        openings >= 9 && shaken >= 4,
        "{openings} openings, {shaken} trees"
    );
}
