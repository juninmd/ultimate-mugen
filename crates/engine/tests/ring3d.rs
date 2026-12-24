use crate::support;
use crate::support::fighters::compiled;
use std::sync::Arc;
use support::*;
use ume_engine::ai::Ai;
use ume_engine::chardef::{CharDef, Sprite};
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::Match;
use ume_engine::ring3d::RING_RADIUS;

const JAB_STATE: i32 = 201;

fn sprite_fighter(height: f32) -> Arc<CharDef> {
    let mut def = Arc::into_inner(mugen_char("small", "")).expect("a fresh fighter has one owner");
    def.sprites.insert((0, 0), Sprite { image: None, width: 40.0, height, axis_x: 20.0, axis_y: height, scale: 1.0 });
    Arc::new(def)
}

#[test]
fn a_small_sprite_fighter_grows_to_stand_beside_a_3d_one() {
    let growth = |height: f32| {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(sprite_fighter(height), 0, 1, 1);
        m.add_player(compiled("kaito"), 1, 6, 2);
        let before = [m.fighters[0].lscl, m.fighters[1].lscl];
        m.enable_ring3d();
        assert_eq!(m.fighters[1].lscl, before[1], "original fighters keep their size");
        m.fighters[0].lscl / before[0]
    };
    assert!((growth(46.0) - 2.0).abs() < 0.01, "half the height doubles");
    assert_eq!(growth(110.0), 1.0, "a tall fighter keeps his size");
    assert!(growth(10.0) <= 2.2, "a tiny one never becomes a giant blur");
}

fn ring(ids: [&str; 2]) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    for (side, id) in ids.into_iter().enumerate() {
        m.add_player(compiled(id), side, 6, side as i32 + 1);
    }
    m.enable_ring3d();
    m.start_round();
    for _ in 0..600 {
        if m.round_state == 2 && m.fighters.iter().all(|f| f.ctrl) {
            break;
        }
        m.tick(&[0, 0]);
    }
    m
}

fn place(m: &Match, i: usize) -> [f32; 2] {
    m.ring3d.as_ref().unwrap().point(m.fighters[i].pos.x, m.fighters[i].drift.side)
}

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn walking_sideways_circles_the_rival_without_moving_him() {
    let mut m = ring(["kaito", "kaito"]);
    let (me, foe) = (place(&m, 0), place(&m, 1));
    for _ in 0..60 {
        m.tick(&[k::LANE_DOWN, 0]);
    }
    assert!(gap(place(&m, 1), foe) < 0.5, "the rival stays where he was");
    assert!(gap(place(&m, 0), me) > 100.0, "the fighter really moved in depth");
    assert!((gap(place(&m, 0), foe) - gap(me, foe)).abs() < 1.0, "the distance is the same");
}

#[test]
fn nobody_walks_out_of_the_ring() {
    let mut m = ring(["kaito", "kaito"]);
    for turn in 0..1500 {
        let side = if turn / 200 % 2 == 0 { k::LANE_DOWN } else { k::LANE_UP };
        m.tick(&[k::L | side, k::R | k::LANE_UP]);
        for i in 0..2 {
            let [x, z] = place(&m, i);
            assert!(x.hypot(z) <= RING_RADIUS + 1.0, "fighter {i} left the ring at tick {turn}: {x} {z}");
        }
    }
}

fn jab_damage(dodge: u32) -> f32 {
    let mut m = ring(["kaito", "kaito"]);
    face_off(&mut m, 40.0);
    let start = m.fighters[1].life;
    enter(&mut m, 0, JAB_STATE);
    m.tick(&[0, dodge]);
    for _ in 0..40 {
        m.tick(&[0, 0]);
    }
    start - m.fighters[1].life
}

#[test]
fn a_side_dodge_makes_a_strike_miss() {
    assert!(jab_damage(0) > 0.0, "the strike lands on a rival who stands still");
    assert_eq!(jab_damage(k::DODGE | k::LANE_DOWN), 0.0);
}

fn shot_damage(walk: u32) -> f32 {
    let mut m = ring(["kaito", "kaito"]);
    let shot = mugen_char("shooter", "[Statedef 1000]\ntype = S\nmovetype = A\nphysics = S\nanim = 200\n[State 1000, p]\ntype = Projectile\ntrigger1 = Time = 2\nprojanim = 1000\nvelocity = 3,0\noffset = 20,-40\nattr = S, SP\ndamage = 50\nhitflag = MAF\nguardflag = MA\nprojremovetime = 200\n");
    m.fighters[0].def = shot.clone();
    m.fighters[0].st_def = shot.clone();
    m.fighters[0].anim_def = shot;
    m.fighters[0].pos.x = -120.0;
    m.fighters[1].pos.x = 120.0;
    let start = m.fighters[1].life;
    enter(&mut m, 0, 1000);
    for _ in 0..6 {
        m.tick(&[0, 0]);
    }
    assert_eq!(m.projectiles.len(), 1, "the shot is out");
    for _ in 0..110 {
        m.tick(&[0, walk]);
    }
    start - m.fighters[1].life
}

#[test]
fn a_shot_flies_straight_and_misses_who_walked_aside() {
    assert!(shot_damage(0) > 0.0, "the shot reaches a rival who stands still");
    assert_eq!(shot_damage(k::LANE_UP), 0.0);
}

#[test]
fn depth_input_feeds_the_moves_but_never_crouches_or_jumps() {
    let mut m = ring(["kaito", "kaito"]);
    for dir in [k::D, k::U] {
        for _ in 0..12 {
            m.tick(&[dir | k::MOTION, 0]);
            assert_eq!(m.fighters[0].state_type, 'S');
        }
    }
    for _ in 0..8 {
        m.tick(&[k::JUMP, 0]);
    }
    assert_eq!(m.fighters[0].state_type, 'A', "the jump button jumps");
}

#[test]
fn two_cpus_finish_a_round_and_use_the_depth() {
    let mut m = ring(["kaito", "kaito"]);
    let mut cpus = [Ai::new(6, 11), Ai::new(6, 23)];
    let (mut hits, mut turned) = (0, 0.0f32);
    let life = m.fighters[0].life + m.fighters[1].life;
    for _ in 0..3600 {
        let bits: Vec<u32> = (0..2).map(|i| cpus[i].poll(&m, i)).collect();
        let before = m.ring3d.as_ref().unwrap().angle;
        m.tick(&bits);
        turned += (m.ring3d.as_ref().unwrap().angle - before).abs().min(1.0);
        hits += m.events.drain(..).filter(|e| matches!(e, ume_engine::matchs::Event::Hit { .. })).count();
        if m.round_state != 2 {
            break;
        }
    }
    assert!(hits > 8, "they still reach each other: {hits} hits");
    assert!(turned > 1.0, "they circle: {turned} rad");
    assert!(m.fighters.iter().take(2).map(|f| f.life).sum::<f32>() < life * 0.8);
}
