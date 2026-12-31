use crate::support;
use support::*;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;

fn squad(per_side: usize, simul: bool, seed: u32) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.team_simul = simul;
    m.rng = seed;
    for side in 0..2 {
        for k in 0..per_side {
            m.add_player(mugen_char(&format!("f{side}{k}"), ""), side, 0, 1);
        }
    }
    m.set_zoom_for_teams(per_side, 0.5);
    m.start_round();
    m
}

fn xs(m: &Match) -> Vec<f32> {
    m.roots().map(|f| f.pos.x).collect()
}

#[test]
fn seven_a_side_spawns_spread_out_and_apart() {
    let m = squad(7, true, 12345);
    let mut sorted = xs(&m);
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(sorted.len(), 14);
    for pair in sorted.windows(2) {
        assert!(
            pair[1] - pair[0] >= 8.0,
            "fighters never spawn on top of each other: {sorted:?}"
        );
    }
    let (lo, hi) = (
        m.stage.bound_left - m.view_w / 2.0,
        m.stage.bound_right + m.view_w / 2.0,
    );
    assert!(
        sorted.iter().all(|&x| x >= lo && x <= hi),
        "spawns stay inside the playable stage"
    );
}

#[test]
fn spawns_are_random_but_reproducible_from_the_seed() {
    assert_eq!(
        xs(&squad(5, true, 7)),
        xs(&squad(5, true, 7)),
        "same seed, same spawn (replays and rollback)"
    );
    assert_ne!(
        xs(&squad(5, true, 7)),
        xs(&squad(5, true, 99)),
        "another seed gives another layout"
    );
}

#[test]
fn everyone_faces_the_opposing_team() {
    let m = squad(4, true, 31);
    let centre = |side: usize| {
        let v: Vec<f32> = m
            .roots()
            .filter(|f| f.side == side)
            .map(|f| f.pos.x)
            .collect();
        v.iter().sum::<f32>() / v.len() as f32
    };
    for f in m.roots() {
        let foe = centre(1 - f.side);
        assert_eq!(
            f.facing > 0.0,
            foe >= f.pos.x,
            "{} faces its foes",
            f.def.name
        );
    }
}

#[test]
fn classic_one_on_one_keeps_the_fixed_spots() {
    let m = squad(1, false, 5);
    let (a, b) = (
        m.roots().next().unwrap().pos.x,
        m.roots().nth(1).unwrap().pos.x,
    );
    assert_eq!((a, b), (m.stage.p1x, m.stage.p2x));
}

fn side_xs(m: &Match, side: usize) -> Vec<f32> {
    m.roots()
        .filter(|f| f.side == side)
        .map(|f| f.pos.x)
        .collect()
}

#[test]
fn each_team_starts_on_its_own_side_far_from_the_other() {
    for (per_side, seed) in [(2, 3), (4, 11), (5, 7), (5, 99), (7, 12345)] {
        let m = squad(per_side, true, seed);
        let left = side_xs(&m, 0);
        let right = side_xs(&m, 1);
        let front_left = left.iter().cloned().fold(f32::MIN, f32::max);
        let front_right = right.iter().cloned().fold(f32::MAX, f32::min);
        let duel_gap = m.stage.p2x - m.stage.p1x;
        assert!(
            front_right - front_left >= duel_gap,
            "{per_side}v{per_side}: the closest foes start at least a 1v1 distance apart: {left:?} | {right:?}"
        );
    }
}

#[test]
fn whole_squads_start_inside_the_opening_camera() {
    for per_side in [3, 5, 7] {
        let m = squad(per_side, true, 21);
        let half = m.view_w / 2.0;
        for x in xs(&m) {
            assert!(
                (x - m.camera.x).abs() <= half - 20.0,
                "{per_side}v{per_side}: {x} is visible at FIGHT"
            );
        }
    }
}

#[test]
fn each_leader_starts_at_the_front_of_its_team() {
    for seed in [1, 7, 42, 99] {
        let m = squad(5, true, seed);
        for side in 0..2 {
            let v = side_xs(&m, side);
            let front = if side == 0 {
                v.iter().cloned().fold(f32::MIN, f32::max)
            } else {
                v.iter().cloned().fold(f32::MAX, f32::min)
            };
            assert_eq!(
                v[0], front,
                "side {side} leader leads the charge (seed {seed}): {v:?}"
            );
        }
    }
}
