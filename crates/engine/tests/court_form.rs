use crate::storm_form::{kfm, storm_events, HERO, VILLAIN};
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::input::k;
use ume_engine::matchs::{Court, Match, OrdealEvent, Rite, ORDER_TICKS};

pub const GUARDS: usize = 5;
const FIRST: usize = 2;
pub const HEAVY: usize = FIRST + GUARDS - 1;

pub fn hall() -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.team_simul = true;
    m.final_boss = true;
    m.add_player(kfm(), 0, 0, 1);
    for palette in 0..=GUARDS {
        m.add_player(kfm(), 1, 0, palette as i32 + 2);
    }
    m.start_round();
    assert!(m.enable_ordeal(Rite::Court));
    opens(&mut m);
    m
}

fn opens(m: &mut Match) {
    while m.round_state != 2 {
        tick(m);
    }
}

pub fn court(m: &Match) -> &Court {
    &m.ordeal.as_ref().unwrap().court
}

pub fn tick(m: &mut Match) -> Vec<OrdealEvent> {
    m.tick(&[0; GUARDS + 2]);
    storm_events(m)
}

pub fn standing(m: &Match) -> Vec<usize> {
    (FIRST..FIRST + GUARDS)
        .filter(|&i| court(m).fields(m.fighters[i].id))
        .collect()
}

pub fn crowd_in(m: &mut Match) -> Vec<usize> {
    for _ in 0..ORDER_TICKS + 200 {
        tick(m);
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        let guards = standing(m);
        if guards.len() >= 3 {
            for &i in &guards {
                m.fighters[i].unhittable = 0;
            }
            return guards;
        }
    }
    panic!("the first wave never came");
}

fn blow(attr: &str) -> HitDefData {
    HitDefData {
        damage: 80.0,
        guard_damage: 20.0,
        pause_p2: 12,
        guard_pause_p2: 12,
        guard_hit_time: 20,
        hitflag: "MAFD".into(),
        guardflag: "MA".into(),
        attr_state: "S".into(),
        attr_kind: vec![attr.into()],
        ground_hit_time: 20,
        ground_vel: [-6.0, -4.0],
        fall: true,
        p1stateno: -1,
        p2stateno: -1,
        kill: true,
        ..Default::default()
    }
}

pub fn fell(m: &mut Match, i: usize) {
    m.fighters[i].life = 0.0;
    m.fighters[i].alive = false;
}

fn clear_the_hall(m: &mut Match) -> (u32, usize) {
    let (mut felled, mut crowd) = (0, 0);
    let round = m.round_no;
    for _ in 0..6000 {
        for event in tick(m) {
            felled += u32::from(matches!(event, OrdealEvent::Felled { .. }));
        }
        if m.round_state != 2 || m.round_no != round {
            return (felled, crowd);
        }
        m.fighters[HERO].life = m.fighters[HERO].life_max;
        let guards = standing(m);
        crowd = crowd.max(guards.len());
        if m.game_time % 40 == 0 {
            if let Some(&i) = guards.first() {
                fell(m, i);
            }
        }
    }
    panic!("the horde never ended");
}

#[test]
fn he_watches_from_the_throne_out_of_reach_while_guards_come() {
    let mut m = hall();
    let guards = crowd_in(&mut m);
    assert_eq!(guards.len(), 3);
    let throne = &m.fighters[VILLAIN];
    assert!(throne.ikemen.standby && throne.alive);
    let life = throne.life;
    m.fighters[HERO].pos.x = m.fighters[VILLAIN].pos.x - 20.0;
    for _ in 0..90 {
        for &i in &guards {
            m.fighters[i].life = m.fighters[i].life_max;
        }
        m.tick(&[k::X, k::X, 0, 0, 0, 0, 0]);
        assert_eq!(m.fighters[VILLAIN].move_type, 'I');
    }
    assert_eq!(m.fighters[VILLAIN].life, life);
    let aimed = m.enemy(HERO, 0).unwrap();
    assert!(
        guards.contains(&aimed),
        "the player faces a guard, not the throne"
    );
}

#[test]
fn a_blow_from_a_guard_hurts_without_stopping_the_player() {
    for (attr, shot, custom) in [
        ("NA", false, -1),
        ("SA", false, -1),
        ("HA", false, -1),
        ("SP", true, -1),
        ("NT", false, 820),
    ] {
        let mut m = hall();
        let guard = crowd_in(&mut m)[0];
        let mut hit = blow(attr);
        hit.p2stateno = custom;
        let f = &m.fighters[HERO];
        let (life, state, vel) = (f.life, f.state_no, f.vel);
        assert!(f.ctrl);
        m.apply_hit(guard, HERO, &hit, (0.0, -50.0), shot.then_some((1, 1.0)));
        let f = &m.fighters[HERO];
        assert!(f.life < life, "{attr} still hurts");
        assert!(
            life - f.life <= f.life_max * 0.04,
            "{attr} took {}",
            life - f.life
        );
        assert_eq!(
            (f.ctrl, f.move_type, f.state_no, f.hit_shake, f.hit_pause),
            (true, 'I', state, 0, 0),
            "{attr}"
        );
        assert_eq!((f.vel.x, f.vel.y), (vel.x, vel.y), "{attr} does not push");
    }
}

#[test]
fn the_player_finishes_a_strike_while_the_horde_beats_on_him() {
    let mut m = hall();
    let guards = crowd_in(&mut m);
    let mut bits = [0; GUARDS + 2];
    bits[HERO] = k::X;
    m.tick(&bits);
    m.tick(&bits);
    let (state, start) = (m.fighters[HERO].state_no, m.fighters[HERO].state_time);
    assert_eq!(m.fighters[HERO].move_type, 'A');
    for turn in 0..6 {
        m.apply_hit(
            guards[turn % guards.len()],
            HERO,
            &blow("NA"),
            (0.0, -50.0),
            None,
        );
        tick(&mut m);
    }
    let f = &m.fighters[HERO];
    assert_eq!((f.move_type, f.state_no), ('A', state));
    assert!(f.state_time >= start + 5, "the strike kept its pace");
}

#[test]
fn a_raised_guard_stops_the_damage_and_does_not_lock_the_player() {
    let mut m = hall();
    let guard = crowd_in(&mut m)[0];
    m.fighters[HERO].pos.x = 0.0;
    m.fighters[guard].pos.x = 40.0;
    let mut bits = [0; GUARDS + 2];
    bits[HERO] = k::L;
    m.fighters[HERO].facing = 1.0;
    m.fighters[guard].move_type = 'A';
    m.tick(&bits);
    m.fighters[guard].move_type = 'A';
    m.fighters[HERO].state_no = 130;
    let life = m.fighters[HERO].life;
    m.apply_hit(guard, HERO, &blow("NA"), (0.0, -50.0), None);
    let f = &m.fighters[HERO];
    assert_ne!(f.move_type, 'H');
    assert_eq!(f.hit_shake, 0);
    assert_eq!(f.life, life, "a raised guard takes nothing");
}

#[test]
fn the_horde_can_still_knock_him_out() {
    let mut m = hall();
    let guard = crowd_in(&mut m)[0];
    m.fighters[HERO].life = 3.0;
    m.apply_hit(guard, HERO, &blow("NA"), (0.0, -50.0), None);
    assert!(!m.fighters[HERO].alive);
    for _ in 0..5 {
        tick(&mut m);
    }
    assert_eq!((m.round_state, m.winner_side), (3, 1));
}

#[test]
fn guards_are_still_stopped_by_the_player() {
    let mut m = hall();
    let guard = crowd_in(&mut m)[0];
    m.apply_hit(HERO, guard, &blow("NA"), (0.0, -50.0), None);
    assert_eq!(m.fighters[guard].move_type, 'H');
}

#[test]
fn every_fallen_guard_takes_a_piece_of_his_life_and_the_last_one_ends_the_round() {
    let mut m = hall();
    let guard = crowd_in(&mut m)[0];
    let (life, total) = (m.fighters[VILLAIN].life_max, court(&m).total());
    fell(&mut m, guard);
    let events = tick(&mut m);
    assert!(
        events.contains(&OrdealEvent::Felled {
            x: m.fighters[guard].pos.x,
            left: total - 1
        }),
        "{events:?}"
    );
    let share = m.fighters[VILLAIN].life / life;
    assert!(
        (share - (total - 1) as f32 / total as f32).abs() < 0.01,
        "{share}"
    );
    let (felled, crowd) = clear_the_hall(&mut m);
    assert_eq!(felled, total - 1);
    assert!((3..=GUARDS).contains(&crowd));
    assert_eq!((m.round_state, m.winner_side), (3, 0));
}

#[test]
fn the_second_round_brings_a_larger_horde_with_tougher_guards() {
    let mut m = hall();
    let first = court(&m).total();
    let light = crowd_in(&mut m)[0];
    let life = m.fighters[light].life_max;
    clear_the_hall(&mut m);
    while m.round_no == 1 {
        tick(&mut m);
    }
    opens(&mut m);
    assert!(m.fighters[VILLAIN].life == m.fighters[VILLAIN].life_max && court(&m).total() > first);
    let light = crowd_in(&mut m)[0];
    assert!(m.fighters[light].life_max > life);
    clear_the_hall(&mut m);
    for _ in 0..900 {
        tick(&mut m);
    }
    assert_eq!((m.match_over, m.wins, m.round_state), (true, [2, 0], 4));
}
