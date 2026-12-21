use crate::swarm::swarm_match;

use ume_engine::ai::Ai;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::Match;

fn settle(m: &mut Match) {
    let inputs = vec![0; m.root_indices().len()];
    m.tick(&inputs);
}

fn sides(m: &Match, side: usize) -> Vec<usize> {
    m.root_indices()
        .into_iter()
        .filter(|&i| m.fighters[i].side == side)
        .collect()
}

#[test]
fn every_squad_member_gets_one_foe_and_the_rest_of_the_horde_waits() {
    let m = swarm_match(2, 6, 100);
    let squad = sides(&m, 0);
    let horde = sides(&m, 1);
    let partners: Vec<usize> = squad
        .iter()
        .map(|&p| m.duel_partner(p).expect("each squad member has a duel"))
        .collect();
    assert_ne!(
        partners[0], partners[1],
        "two squad members never share one foe"
    );
    for (&p, &f) in squad.iter().zip(&partners) {
        assert_eq!(m.duel_partner(f), Some(p));
        assert!(!m.arena_waits(f));
    }
    let waiting = horde.iter().filter(|&&f| m.arena_waits(f)).count();
    assert_eq!(waiting, horde.len() - squad.len());
}

#[test]
fn the_foe_closest_to_a_player_is_the_one_who_duels() {
    let mut m = swarm_match(1, 3, 100);
    let player = sides(&m, 0)[0];
    let horde = sides(&m, 1);
    for (n, &f) in horde.iter().enumerate() {
        m.fighters[f].pos.x = m.fighters[player].pos.x + 300.0 + n as f32 * 400.0;
    }
    settle(&mut m);
    assert_eq!(m.duel_partner(player), Some(horde[0]));
    m.fighters[horde[2]].pos.x = m.fighters[player].pos.x - 120.0;
    settle(&mut m);
    assert_eq!(
        m.duel_partner(player),
        Some(horde[2]),
        "walking up to a waiting foe starts that duel"
    );
    assert!(m.arena_waits(horde[0]));
}

#[test]
fn a_fallen_duelist_hands_the_fight_to_the_next_closest_foe() {
    let mut m = swarm_match(1, 3, 100);
    let player = sides(&m, 0)[0];
    let first = m.duel_partner(player).unwrap();
    m.fighters[first].life = 0.0;
    m.fighters[first].alive = false;
    settle(&mut m);
    let next = m.duel_partner(player).expect("another foe takes over");
    assert_ne!(next, first);
    assert!(!m.arena_waits(next));
}

#[test]
fn a_waiting_foe_backs_off_when_the_player_is_close_and_walks_in_when_far() {
    let mut m = swarm_match(1, 3, 100);
    let player = sides(&m, 0)[0];
    let horde = sides(&m, 1);
    let px = m.fighters[player].pos.x;
    m.fighters[horde[0]].pos.x = px + 100.0;
    m.fighters[horde[1]].pos.x = px + 250.0;
    m.fighters[horde[2]].pos.x = px - 2000.0;
    settle(&mut m);
    assert!(m.arena_waits(horde[1]) && m.arena_waits(horde[2]));
    let mut near = Ai::new(4, 7);
    let mut far = Ai::new(4, 9);
    assert_eq!(
        near.poll(&m, horde[1]) & (k::L | k::R),
        k::R,
        "too close: step away from the duel"
    );
    assert_eq!(
        far.poll(&m, horde[2]) & (k::L | k::R),
        k::R,
        "too far: come back toward the squad"
    );
    assert_eq!(
        near.poll(&m, horde[1]) & (k::A | k::B | k::C | k::X | k::Y | k::Z),
        0,
        "a waiting foe does not attack"
    );
}

#[test]
fn foes_spawn_spread_out_around_the_squad() {
    let m = swarm_match(3, 12, 100);
    let squad: Vec<f32> = sides(&m, 0).iter().map(|&i| m.fighters[i].pos.x).collect();
    let mut horde: Vec<f32> = sides(&m, 1).iter().map(|&i| m.fighters[i].pos.x).collect();
    for x in &horde {
        let gap = squad.iter().map(|s| (s - x).abs()).fold(f32::MAX, f32::min);
        assert!(gap >= 590.0, "a foe spawned {gap} px from the squad");
        assert!(x.abs() < m.arena_half);
    }
    horde.sort_by(f32::total_cmp);
    let tightest = horde
        .windows(2)
        .map(|w| w[1] - w[0])
        .fold(f32::MAX, f32::min);
    assert!(
        tightest >= 25.0,
        "foes spawn on top of each other ({tightest} px)"
    );
}
