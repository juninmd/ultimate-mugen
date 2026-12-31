use crate::storm_form::{ordeal_match, run, storm_events, strike, HERO, VILLAIN};
use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{
    Match, Mirage, OrdealEvent, Rite, CLARITY_TICKS, ENGINE_STATE_BOSS_STUN, IMAGE_STEP, MAX_IMAGES,
};

const HOME: f32 = 260.0;

fn garden() -> Match {
    let mut m = ordeal_match(Rite::Mirage);
    hold(&mut m, HOME - 900.0, HOME, 0);
    m
}

fn mirage(m: &Match) -> &Mirage {
    &m.ordeal.as_ref().unwrap().mirage
}

fn images(m: &Match) -> Vec<f32> {
    let own = m.fighters[VILLAIN].pos.x;
    mirage(m).gaps().map(|gap| own + gap).collect()
}

fn hold(m: &mut Match, hero: f32, villain: f32, bits: u32) -> Vec<OrdealEvent> {
    m.ordeal.as_mut().unwrap().perils = Default::default();
    m.fighters[HERO].pos.x = hero;
    m.fighters[VILLAIN].pos.x = villain;
    m.tick(&[bits, 0]);
    storm_events(m)
}

fn punch(m: &mut Match, hero: f32, villain: f32) -> Vec<OrdealEvent> {
    let mut events = vec![];
    for tick in 0..14 {
        let bits = if tick < 3 { k::X } else { 0 };
        events.extend(hold(m, hero, villain, bits));
    }
    events
}

fn opened(events: &[OrdealEvent]) -> bool {
    let open = |e: &OrdealEvent| matches!(e, OrdealEvent::Opened { .. });
    events.iter().any(open)
}

fn popped(events: &[OrdealEvent]) -> usize {
    let pop = |e: &&OrdealEvent| matches!(e, OrdealEvent::Popped { .. });
    events.iter().filter(pop).count()
}

#[test]
fn four_of_her_stand_in_a_row_and_she_may_be_any_of_them() {
    let mut seats = std::collections::BTreeSet::new();
    for seed in 1..=40u32 {
        let mut m = ordeal_match(Rite::Mirage);
        m.rng = seed.wrapping_mul(0x9E37_79B1);
        m.ordeal.as_mut().unwrap().crack = 2;
        run(&mut m, 2);
        while images(&m).is_empty() {
            hold(&mut m, HOME - 900.0, HOME, 0);
        }
        let mut row = images(&m);
        assert_eq!(row.len(), MAX_IMAGES);
        seats.insert(row.iter().filter(|x| **x < HOME).count());
        row.push(HOME);
        row.sort_by(f32::total_cmp);
        assert!(row
            .windows(2)
            .all(|p| (p[1] - p[0] - IMAGE_STEP).abs() < 0.1));
    }
    assert_eq!(seats.len(), MAX_IMAGES + 1);
}

#[test]
fn a_blow_on_the_true_one_unmasks_her_and_a_shot_does_not() {
    let mut m = garden();
    assert_eq!(strike(&mut m, "SP", true), 0.0);
    hold(&mut m, HOME - 900.0, HOME, 0);
    assert_eq!(images(&m).len(), MAX_IMAGES);
    assert_eq!(strike(&mut m, "NA", false), 0.0);
    let events = hold(&mut m, HOME - 900.0, HOME, 0);
    assert!(opened(&events));
    assert_eq!(m.fighters[VILLAIN].state_no, ENGINE_STATE_BOSS_STUN);
    assert!(images(&m).is_empty(), "her images go with the mask");
    assert!(strike(&mut m, "SA", false) > 0.0);
}

#[test]
fn a_blow_on_an_image_bursts_it_in_the_face_of_whoever_struck() {
    let mut m = garden();
    let target = images(&m)[0];
    let before = m.fighters[HERO].life;
    m.fighters[HERO].facing = 1.0;
    let events = punch(&mut m, target - 34.0, HOME);
    assert_eq!(popped(&events), 1);
    assert!(!opened(&events));
    assert!(m.fighters[HERO].life < before);
    assert_eq!(images(&m).len(), MAX_IMAGES - 1);
    assert!(!images(&m).contains(&target));
}

#[test]
fn a_struck_lantern_shows_the_truth_for_a_moment_and_then_needs_rest() {
    let mut m = garden();
    let lamp = mirage(&m).lamps()[0].x;
    let events = punch(&mut m, lamp, HOME + 600.0);
    let lit = |e: &OrdealEvent| matches!(e, OrdealEvent::Lit { .. });
    assert!(events.iter().any(lit));
    assert!(mirage(&m).clarity > 0);
    for _ in 0..CLARITY_TICKS {
        hold(&mut m, lamp, HOME + 600.0, 0);
    }
    assert_eq!(mirage(&m).clarity, 0);
    assert!(!punch(&mut m, lamp, HOME + 600.0).iter().any(lit));
}

#[test]
fn no_image_ever_stands_outside_the_map() {
    let mut m = garden();
    let edge = m.arena_half;
    for x in [-edge, -edge + 200.0, 0.0, edge - 200.0, edge] {
        hold(&mut m, 0.0, x, 0);
        hold(&mut m, 0.0, x, 0);
        assert!(
            images(&m).iter().all(|x| x.abs() < edge),
            "{:?}",
            images(&m)
        );
    }
    for rite in [Rite::Tempest, Rite::Moonless] {
        assert!(ordeal_match(rite).ordeal.unwrap().mirage.lamps().is_empty());
    }
}

#[test]
fn she_hides_among_new_images_after_the_wind_globe() {
    let mut m = garden();
    strike(&mut m, "NA", false);
    let mut back = false;
    for _ in 0..500 {
        let events = run(&mut m, 1);
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        back |= events
            .iter()
            .any(|e| matches!(e, OrdealEvent::Dealt { .. }));
        if back {
            break;
        }
    }
    assert!(back);
    assert_eq!(images(&m).len(), MAX_IMAGES);
}

#[test]
fn a_cpu_ally_finds_the_true_one_again_and_again() {
    let (mut openings, mut pops) = (0, 0);
    for seed in 0..6 {
        let mut m = ordeal_match(Rite::Mirage);
        m.rng = 77 + seed;
        let mut minds = [Ai::new(8, 5 + seed), Ai::new(8, 90 + seed)];
        for _ in 0..4800 {
            m.fighters[HERO].life = m.fighters[HERO].life_max;
            m.fighters[VILLAIN].life = m.fighters[VILLAIN].life.max(400.0);
            let bits = [minds[0].poll(&m, HERO), minds[1].poll(&m, VILLAIN)];
            m.tick(&bits);
            let events = storm_events(&mut m);
            openings += usize::from(opened(&events));
            pops += popped(&events);
        }
    }
    println!("{openings} openings and {pops} images burst in 8 minutes of fight");
    assert!(openings >= 9, "{openings} openings");
}
