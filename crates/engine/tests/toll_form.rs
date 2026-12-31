use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{
    Match, OrdealEvent, Rite, Toll, BELL_REST, ENGINE_STATE_BOSS_STUN, PARRY_TICKS, TOLL_REST,
};

const MIDDLE: usize = 1;

fn field() -> Match {
    let mut m = ordeal_match(Rite::Toll);
    let x = toll(&m).bells()[MIDDLE].x;
    m.fighters[HERO].pos.x = x;
    m.fighters[VILLAIN].pos.x = x + 500.0;
    m
}

fn toll(m: &Match) -> &Toll {
    &m.ordeal.as_ref().unwrap().toll
}

fn left(m: &Match) -> Option<i32> {
    toll(m).duel.map(|duel| duel.left)
}

fn step(m: &mut Match, bits: u32) -> Vec<OrdealEvent> {
    m.tick(&[bits, 0]);
    storm_events(m)
}

fn ring(m: &mut Match) -> Vec<OrdealEvent> {
    let mut events = vec![];
    for tick in 0..40 {
        m.ordeal.as_mut().unwrap().perils = Default::default();
        events.extend(step(m, if tick < 3 { k::X } else { 0 }));
        if left(m).is_some() {
            return events;
        }
    }
    panic!("the bell never answered the blow");
}

fn duel(m: &mut Match, back: impl Fn(i32) -> bool) -> Vec<OrdealEvent> {
    let mut events = vec![];
    while let Some(ticks) = left(m) {
        events.extend(step(m, if back(ticks) { k::L } else { 0 }));
    }
    events
}

fn has(events: &[OrdealEvent], wanted: fn(&OrdealEvent) -> bool) -> bool {
    events.iter().any(wanted)
}

fn lost(m: &Match) -> f32 {
    let f = &m.fighters[HERO];
    1.0 - f.life / f.life_max
}

#[test]
fn no_blow_hurts_him_until_his_draw_is_turned() {
    for (attr, shot) in [("NA", false), ("NT", false), ("HA", false), ("HP", true)] {
        assert_eq!(strike(&mut field(), attr, shot), 0.0, "{attr}");
    }
}

#[test]
fn a_struck_bell_calls_the_duel_and_then_rests() {
    let mut m = field();
    let events = ring(&mut m);
    assert!(has(&events, |e| matches!(e, OrdealEvent::Rung { .. })));
    let rest = toll(&m).bells()[MIDDLE].rest;
    assert!(rest > BELL_REST - 5);
    duel(&mut m, |_| false);
    run(&mut m, 60);
    m.fighters[HERO].pos.x = toll(&m).bells()[MIDDLE].x;
    for tick in 0..30 {
        step(&mut m, if tick < 3 { k::X } else { 0 });
    }
    assert_eq!(left(&m), None, "a resting bell stays silent");
}

#[test]
fn a_guard_raised_at_the_last_moment_turns_the_cut_and_opens_him() {
    for at in [2, 8, PARRY_TICKS - 2] {
        let mut m = field();
        ring(&mut m);
        let events = duel(&mut m, |ticks| ticks <= at);
        assert!(
            has(&events, |e| matches!(e, OrdealEvent::Parried { .. })),
            "{at}"
        );
        assert!(has(&events, |e| matches!(e, OrdealEvent::Opened { .. })));
        assert_eq!(lost(&m), 0.0);
        assert_eq!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
        assert!(strike(&mut m, "SA", false) > 0.0);
    }
}

#[test]
fn a_guard_held_from_the_start_only_softens_the_cut() {
    let mut m = field();
    ring(&mut m);
    let events = duel(&mut m, |_| true);
    let softened = |e: &OrdealEvent| matches!(e, OrdealEvent::Slashed { braced: true, .. });
    assert!(has(&events, softened));
    assert!((lost(&m) - 0.04).abs() < 0.005, "{}", lost(&m));
    assert_eq!(m.ordeal.as_ref().unwrap().crack, 0);
}

#[test]
fn one_who_never_guards_or_keeps_tapping_takes_the_whole_cut() {
    for tapping in [false, true] {
        let mut m = field();
        ring(&mut m);
        let events = duel(&mut m, |ticks| tapping && ticks % 10 < 5);
        let whole = |e: &OrdealEvent| matches!(e, OrdealEvent::Slashed { braced: false, .. });
        assert!(has(&events, whole), "tapping {tapping}");
        assert!((lost(&m) - 0.12).abs() < 0.005, "{}", lost(&m));
    }
}

#[test]
fn the_great_bell_calls_the_duel_when_nobody_does() {
    let mut m = field();
    m.fighters[HERO].pos.x = 200.0;
    let mut tolls = 0;
    for _ in 0..TOLL_REST * 4 {
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        let rung = |e: &OrdealEvent| matches!(e, OrdealEvent::Rung { .. });
        tolls += usize::from(has(&step(&mut m, 0), rung));
        if left(&m).is_some() {
            assert!(
                !m.ordeal.as_ref().unwrap().rages(),
                "nothing else moves in a duel"
            );
        }
    }
    assert!((2..=4).contains(&tolls), "{tolls} tolls");
    for rite in [Rite::Tempest, Rite::Deck] {
        assert!(toll(&ordeal_match(rite)).bells().is_empty());
    }
}

#[test]
fn a_cpu_ally_rings_and_turns_the_cut_again_and_again() {
    let (mut openings, mut tolls) = (0, 0);
    for seed in 0..6 {
        let mut m = field();
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..4800 {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
            m.fighters[VILLAIN].life = m.fighters[VILLAIN].life.max(400.0);
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            let events = storm_events(&mut m);
            openings += usize::from(has(&events, |e| matches!(e, OrdealEvent::Opened { .. })));
            tolls += usize::from(has(&events, |e| matches!(e, OrdealEvent::Rung { .. })));
        }
    }
    println!("{tolls} duels and {openings} openings in 8 minutes of fight");
    assert!(
        openings >= 9 && openings < tolls,
        "{openings} openings in {tolls} duels"
    );
}
