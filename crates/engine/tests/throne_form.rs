use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{
    Match, OrdealEvent, PerilKind, Rite, CRACK_TICKS, ENGINE_STATE_BOSS_STUN, PILLAR_HEALTH,
    PILLAR_STEP,
};

const FAR: f32 = 1500.0;

fn throne() -> Match {
    let mut m = ordeal_match(Rite::Throne);
    m.fighters[VILLAIN].pos.x = FAR;
    m
}

fn standing(m: &Match) -> usize {
    m.ordeal.as_ref().unwrap().shrine.standing()
}

fn chips(events: &[OrdealEvent]) -> usize {
    let chip = |e: &&OrdealEvent| matches!(e, OrdealEvent::Chipped { .. });
    events.iter().filter(chip).count()
}

fn opened(events: &[OrdealEvent]) -> bool {
    let open = |e: &OrdealEvent| matches!(e, OrdealEvent::Opened { .. });
    events.iter().any(open)
}

fn punch(m: &mut Match, side: usize) -> Vec<OrdealEvent> {
    let mut bits = [0, 0];
    bits[side] = k::X;
    for _ in 0..3 {
        m.tick(&bits);
    }
    for _ in 0..27 {
        m.tick(&[0, 0]);
    }
    storm_events(m)
}

fn topple(m: &mut Match, x: f32) -> Vec<OrdealEvent> {
    let mut events = vec![];
    let before = standing(m);
    for _ in 0..PILLAR_HEALTH * 3 {
        m.fighters[HERO].pos.x = x;
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        events.extend(punch(m, HERO));
        if standing(m) < before {
            break;
        }
    }
    events
}

fn topple_all(m: &mut Match) -> Vec<OrdealEvent> {
    [-PILLAR_STEP, 0.0, PILLAR_STEP]
        .iter()
        .flat_map(|&x| topple(m, x))
        .collect()
}

#[test]
fn the_shield_of_the_prince_turns_away_every_blow_while_one_pillar_stands() {
    let mut m = throne();
    topple(&mut m, 0.0);
    assert_eq!(standing(&m), 2);
    for (attr, shot) in [("NA", false), ("NT", false), ("HA", false), ("HP", true)] {
        assert_eq!(strike(&mut m, attr, shot), 0.0, "{attr}");
    }
}

#[test]
fn only_the_fall_of_the_third_pillar_opens_him() {
    let mut m = throne();
    assert!(!opened(&topple(&mut m, -PILLAR_STEP)));
    assert!(!opened(&topple(&mut m, 0.0)));
    assert!(opened(&topple(&mut m, PILLAR_STEP)));
    assert_eq!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
    assert!(
        !m.ordeal.as_ref().unwrap().rages(),
        "his lasers go out with the shield"
    );
    assert!(strike(&mut m, "SA", false) > 0.0);
}

#[test]
fn the_last_pillar_drags_him_down_beside_the_player() {
    let mut m = throne();
    topple_all(&mut m);
    run(&mut m, 30);
    let gap = (m.fighters[VILLAIN].pos.x - PILLAR_STEP).abs();
    assert!(gap < 110.0, "{gap}");
}

#[test]
fn the_pillars_rise_again_once_he_is_whole() {
    let mut m = throne();
    topple_all(&mut m);
    assert_eq!(standing(&m), 0);
    let events = run(&mut m, CRACK_TICKS + 120);
    assert!(events.iter().any(|e| matches!(e, OrdealEvent::Raised)));
    assert_eq!(standing(&m), 3);
    assert_eq!(strike(&mut m, "NA", false), 0.0);
}

#[test]
fn neither_a_blow_far_from_a_pillar_nor_the_prince_himself_chips_it() {
    let mut m = throne();
    m.fighters[HERO].pos.x = PILLAR_STEP / 2.0;
    assert_eq!(chips(&punch(&mut m, HERO)), 0);
    m.fighters[VILLAIN].pos.x = 0.0;
    assert_eq!(chips(&punch(&mut m, VILLAIN)), 0);
}

#[test]
fn a_laser_lured_over_a_pillar_breaks_it_faster_than_a_fist() {
    let mut m = throne();
    let mut hit = None;
    for _ in 0..4000 {
        m.fighters[HERO].pos.x = 0.0;
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        m.fighters[VILLAIN].pos.x = FAR;
        let events = run(&mut m, 1);
        hit = events.iter().find_map(|e| match e {
            OrdealEvent::Chipped { x, left } => Some((*x, *left)),
            _ => None,
        });
        if hit.is_some() {
            break;
        }
    }
    let (x, left) = hit.expect("no laser ever crossed the middle pillar");
    assert_eq!(x, 0.0);
    assert!(PILLAR_HEALTH - left > 1);
}

#[test]
fn a_laser_chases_the_player_and_can_be_outrun() {
    let mut m = throne();
    let mut from = None;
    for _ in 0..2000 {
        m.fighters[HERO].pos.x = 300.0;
        m.fighters[VILLAIN].pos.x = FAR;
        run(&mut m, 1);
        let ordeal = m.ordeal.as_ref().unwrap();
        let laser = ordeal.live_perils().find(|p| p.kind == PerilKind::Bolt);
        if let Some(laser) = laser {
            from = Some((laser.x, laser.dir));
            break;
        }
    }
    let (x, dir) = from.expect("no laser was called");
    assert!((300.0 - x) * dir > 60.0, "it starts away from him");
    let mut reached = x;
    for _ in 0..150 {
        m.fighters[HERO].pos.x = 300.0 + dir * 260.0;
        run(&mut m, 1);
        let ordeal = m.ordeal.as_ref().unwrap();
        for laser in ordeal.live_perils().filter(|p| p.kind == PerilKind::Bolt) {
            reached = if dir > 0.0 {
                reached.max(laser.x)
            } else {
                reached.min(laser.x)
            };
        }
    }
    assert!(
        (reached - 300.0) * dir > 60.0,
        "it sweeps past where he stood"
    );
    assert!(
        (reached - 300.0) * dir < 200.0,
        "and stops before he is cornered"
    );
}

#[test]
fn a_cpu_ally_brings_the_pillars_down_again_and_again() {
    let (mut openings, mut chipped) = (0, 0);
    for seed in 0..6 {
        let mut m = ordeal_match(Rite::Throne);
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..4800 {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            let events = storm_events(&mut m);
            openings += usize::from(opened(&events));
            chipped += chips(&events);
        }
    }
    println!("{openings} openings and {chipped} chips in 8 minutes of fight");
    assert!(openings >= 9, "{openings} openings");
}
