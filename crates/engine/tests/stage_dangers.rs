use crate::lane_depth::arena;
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_engine::stage_objects::{Breakable, Course, Danger, ObjectEvent};

const WARN: i32 = 30;

fn street() -> Match {
    let mut m = arena(true);
    m.fighters[1].pos.x = m.fighters[0].pos.x + 90.0;
    m
}

fn run(m: &mut Match, ticks: usize) -> Vec<ObjectEvent> {
    let mut seen = vec![];
    for _ in 0..ticks {
        m.tick(&[0, 0]);
        seen.append(&mut m.objects.events);
    }
    seen
}

fn cart(m: &Match, lane: f32) -> Danger {
    let x = m.fighters[0].pos.x - 300.0;
    let course = Course::Rolls {
        speed: 9.0,
        until: x + 700.0,
    };
    let mut danger = Danger::new(0, course, x, lane, WARN);
    danger.half_width = 30.0;
    danger.height = 50.0;
    danger
}

#[test]
fn a_rolling_danger_warns_then_hits_everyone_on_its_lane_once() {
    let mut m = street();
    let life = m.fighters[0].life;
    let danger = cart(&m, 0.0);
    m.objects.threaten(danger);
    run(&mut m, WARN as usize - 1);
    assert_eq!(m.fighters[0].life, life, "the warning does not hurt");
    let seen = run(&mut m, 120);
    let hits = seen
        .iter()
        .filter(|e| matches!(e, ObjectEvent::DangerHit { .. }))
        .count();
    assert_eq!(hits, 2, "hero and foe are each struck once");
    assert!((life - m.fighters[0].life - m.fighters[0].life_max * 0.1).abs() < 0.5);
    assert!(m.objects.dangers.is_empty(), "it leaves the street");
}

#[test]
fn one_step_aside_or_a_jump_escapes_a_rolling_danger() {
    let mut m = street();
    let life = m.fighters[0].life;
    let danger = cart(&m, 0.0);
    m.objects.threaten(danger);
    for tick in 0..150 {
        let held = if tick < 24 { k::LANE_UP | k::MOTION } else { 0 };
        m.tick(&[held, 0]);
    }
    assert_eq!(m.fighters[0].life, life, "walking away works");
    let mut m = street();
    let danger = cart(&m, 0.0);
    m.objects.threaten(danger);
    for tick in 0..150 {
        let held = if (50..54).contains(&tick) {
            k::JUMP | k::MOTION
        } else {
            0
        };
        m.tick(&[held, 0]);
    }
    assert_eq!(m.fighters[0].life, life, "jumping over works");
}

#[test]
fn dangers_finish_foes_but_never_the_hero() {
    let mut m = street();
    m.fighters[0].life = 2.0;
    m.fighters[1].life = 2.0;
    let danger = cart(&m, 0.0);
    m.objects.threaten(danger);
    run(&mut m, 120);
    assert!(m.fighters[0].alive && m.fighters[0].life >= 1.0);
    assert!(!m.fighters[1].alive);
}

#[test]
fn a_falling_danger_only_hurts_where_it_lands() {
    let mut m = street();
    let (x, lives) = (
        m.fighters[0].pos.x,
        [m.fighters[0].life, m.fighters[1].life],
    );
    m.objects
        .threaten(Danger::new(0, Course::Falls, x, 0.0, WARN));
    run(&mut m, 90);
    assert!(m.fighters[0].life < lives[0]);
    assert_eq!(m.fighters[1].life, lives[1]);
}

#[test]
fn a_bomb_is_defused_by_breaking_it_and_blows_when_the_fuse_ends() {
    let blasts = |strike: bool| {
        let mut m = street();
        let mut bomb = Breakable::new(0, m.fighters[0].pos.x + 40.0, 0.0, 14.0, 40.0, 1.0);
        bomb.blast_radius = 90.0;
        bomb.blast_damage = 80.0;
        bomb.fuse = 80;
        bomb.defusable = true;
        m.objects.add(bomb);
        m.fighters[1].pos.x += 200.0;
        let mut seen = vec![];
        for tick in 0..100 {
            let held = if strike && (5..9).contains(&tick) {
                k::X
            } else {
                0
            };
            m.tick(&[held, 0]);
            seen.append(&mut m.objects.events);
        }
        let blown = seen.iter().any(|e| matches!(e, ObjectEvent::Blast { .. }));
        let safe = seen
            .iter()
            .any(|e| matches!(e, ObjectEvent::Defused { .. }));
        (blown, safe)
    };
    assert_eq!(blasts(true), (false, true));
    assert_eq!(blasts(false), (true, false));
}

fn passerby(m: &Match) -> Danger {
    let x = m.fighters[0].pos.x + 40.0;
    let course = Course::Rolls {
        speed: 1.0,
        until: x + 700.0,
    };
    let mut danger = Danger::new(4, course, x, 0.0, 1);
    danger.gentle = true;
    danger
}

#[test]
fn a_gentle_passerby_touches_nobody_and_stands_still_while_it_holds() {
    let mut m = street();
    let life = m.fighters[0].life;
    let mut danger = passerby(&m);
    danger.hold = 30;
    let x = danger.x;
    m.objects.threaten(danger);
    let seen = run(&mut m, 30);
    assert_eq!(m.objects.dangers[0].x, x, "it waits");
    run(&mut m, 40);
    assert!(m.objects.dangers[0].x > x, "then it walks on");
    assert_eq!(m.fighters[0].life, life);
    assert!(seen
        .iter()
        .all(|e| !matches!(e, ObjectEvent::DangerHit { .. })));
}

#[test]
fn only_a_passerby_with_grit_falls_to_a_blow_and_then_leaves() {
    for (grit, falls) in [(0, false), (1, true)] {
        let mut m = street();
        m.fighters[1].pos.x += 400.0;
        let mut danger = passerby(&m);
        danger.grit = grit;
        danger.hold = 400;
        m.objects.threaten(danger);
        let mut seen = vec![];
        for tick in 0..120 {
            let punch = if tick % 30 == 10 { k::X } else { 0 };
            m.tick(&[punch, 0]);
            seen.append(&mut m.objects.events);
        }
        let hero = m.fighters[0].id;
        let struck = seen.iter().any(
            |e| matches!(e, ObjectEvent::DangerStruck { kind: 4, fighter, downed: true, .. } if *fighter == hero),
        );
        assert_eq!(struck, falls, "grit {grit}");
        assert_eq!(m.objects.dangers.is_empty(), falls, "grit {grit}");
    }
}

#[test]
fn a_quake_topples_whoever_stands_and_spares_whoever_jumps() {
    let mut m = street();
    let life = m.fighters[0].life;
    for tick in 0..14 {
        let held = if tick < 4 { k::JUMP | k::MOTION } else { 0 };
        m.tick(&[held, 0]);
    }
    assert!(m.fighters[0].pos.y < -2.0);
    m.quake(0.04, 4.0);
    assert_eq!(m.fighters[0].life, life, "a jump escapes it");
    assert!(m.fighters[1].life < m.fighters[1].life_max);
    assert!(m
        .objects
        .events
        .contains(&ObjectEvent::Quaked { struck: 1 }));
    m.fighters[1].life = 1.0;
    m.fighters[1].pos.y = 0.0;
    m.fighters[0].life = 1.0;
    m.fighters[0].pos.y = 0.0;
    m.quake(0.04, 4.0);
    assert_eq!(m.fighters[0].life, 1.0, "it never finishes the hero");
}
