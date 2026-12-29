use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{
    Match, OrdealEvent, PerilKind, Rite, ENGINE_STATE_BOSS_STUN, FIRE_STEP, FROZEN_TICKS,
    HEAT_FULL, KINDLED, MANTLE,
};

const BETWEEN: f32 = FIRE_STEP / 2.0;

fn whiteout() -> Match {
    let mut m = ordeal_match(Rite::Whiteout);
    m.fighters[HERO].pos.x = BETWEEN;
    m.fighters[VILLAIN].pos.x = 1500.0;
    m
}

fn heat(m: &Match) -> i32 {
    m.ordeal.as_ref().unwrap().hearth.heat(HERO).unwrap()
}

fn mantle(m: &Match) -> i32 {
    m.ordeal.as_ref().unwrap().hearth.mantle
}

fn stand(m: &mut Match, x: f32, ticks: i32) -> Vec<OrdealEvent> {
    let mut seen = vec![];
    for _ in 0..ticks {
        m.fighters[HERO].pos.x = x;
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        m.fighters[VILLAIN].pos.x = 1500.0;
        seen.extend(run(m, 1));
    }
    seen
}

fn chill(m: &mut Match) {
    while heat(m) > KINDLED {
        stand(m, BETWEEN, 1);
    }
}

fn opened(events: &[OrdealEvent]) -> bool {
    let open = |e: &OrdealEvent| matches!(e, OrdealEvent::Opened { .. });
    events.iter().any(open)
}

#[test]
fn only_a_fighter_still_warm_from_the_fire_chips_the_mantle() {
    let mut m = whiteout();
    strike(&mut m, "NA", false);
    assert_eq!(mantle(&m), MANTLE - 1);
    chill(&mut m);
    strike(&mut m, "NA", false);
    assert_eq!(mantle(&m), MANTLE - 1, "cold fists do nothing");
    strike(&mut m, "SP", true);
    assert_eq!(mantle(&m), MANTLE - 1, "nor does a shot");
}

#[test]
fn the_mantle_melts_after_enough_burning_blows_and_no_blow_before_that_hurts() {
    let mut m = whiteout();
    let mut events = vec![];
    for _ in 0..MANTLE {
        assert_eq!(strike(&mut m, "NA", false), 0.0);
        events.extend(run(&mut m, 20));
    }
    assert!(opened(&events));
    assert_eq!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
    assert!(strike(&mut m, "SA", false) > 0.0);
    assert_eq!(mantle(&m), MANTLE, "and it grows back whole");
}

#[test]
fn a_flurry_in_one_instant_counts_as_one_burning_blow() {
    let mut m = whiteout();
    for _ in 0..4 {
        strike(&mut m, "NA", false);
    }
    assert_eq!(mantle(&m), MANTLE - 1);
}

#[test]
fn the_cold_bites_faster_whoever_stands_still_and_the_fire_warms_him_again() {
    let mut idle = whiteout();
    stand(&mut idle, BETWEEN, 100);
    let mut walking = whiteout();
    for _ in 0..100 {
        walking.tick(&[k::R, 0]);
        walking.fighters[HERO].pos.x = BETWEEN;
    }
    assert!(heat(&idle) < heat(&walking));
    chill(&mut idle);
    let events = stand(&mut idle, 0.0, 120);
    let kindled = |e: &OrdealEvent| matches!(e, OrdealEvent::Kindled { .. });
    assert!(events.iter().any(kindled));
    assert_eq!(heat(&idle), HEAT_FULL);
}

#[test]
fn a_fighter_out_of_warmth_freezes_and_then_walks_again() {
    let mut m = whiteout();
    let mut frozen = false;
    for _ in 0..HEAT_FULL + 300 {
        let events = stand(&mut m, BETWEEN, 1);
        let ice = |e: &OrdealEvent| matches!(e, OrdealEvent::Frozen { .. });
        frozen = events.iter().any(ice);
        if frozen {
            break;
        }
    }
    assert!(frozen, "the cold never took him");
    assert_eq!(m.fighters[HERO].state_no, ENGINE_STATE_BOSS_STUN);
    stand(&mut m, BETWEEN, FROZEN_TICKS + 2);
    assert_ne!(m.fighters[HERO].state_no, ENGINE_STATE_BOSS_STUN);
    assert!(m.fighters[HERO].ctrl);
    assert!(heat(&m) > 0);
}

#[test]
fn the_gale_puts_the_fires_out_and_a_blow_lights_them_again() {
    let mut m = whiteout();
    let mut out = None;
    for _ in 0..6000 {
        let events = stand(&mut m, 0.0, 1);
        out = events.iter().find_map(|e| match e {
            OrdealEvent::Doused { x } => Some(*x),
            _ => None,
        });
        if out.is_some() {
            break;
        }
    }
    let x = out.expect("no gale ever crossed a fire");
    let blade = |m: &Match| {
        let ordeal = m.ordeal.as_ref().unwrap();
        let live = ordeal.live_perils().any(|p| p.kind == PerilKind::Blade);
        live
    };
    assert!(blade(&m));
    m.fighters[HERO].pos.x = x;
    let mut lit = false;
    for tick in 0..420 {
        m.fighters[HERO].pos.x = x;
        m.tick(&[if tick % 30 < 3 { k::X } else { 0 }, 0]);
        let events = storm_events(&mut m);
        lit |= events.iter().any(|e| matches!(e, OrdealEvent::Lit { .. }));
    }
    assert!(lit, "long before it comes back by itself");
}

#[test]
fn a_cpu_ally_carries_the_fire_to_her_again_and_again() {
    let (mut openings, mut frozen) = (0, 0);
    for seed in 0..6 {
        let mut m = ordeal_match(Rite::Whiteout);
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..4800 {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            let events = storm_events(&mut m);
            openings += usize::from(opened(&events));
            let ice = |e: &&OrdealEvent| matches!(e, OrdealEvent::Frozen { .. });
            frozen += events.iter().filter(ice).count();
        }
    }
    println!("{openings} openings and {frozen} freezes in 8 minutes of fight");
    assert!(openings >= 9, "{openings} openings");
    assert!(frozen <= 8, "{frozen} freezes");
}
