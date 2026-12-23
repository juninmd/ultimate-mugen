use crate::support;

use crate::swarm::swarm_match;
use support::ticks;
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::{Match, ARENA_MAX_TEAMS};

fn hit() -> HitDefData {
    HitDefData {
        attr_state: "S".into(),
        hitflag: "MAFD".into(),
        damage: 50.0,
        ground_hit_time: 12,
        affect_team: 'E',
        p1stateno: -1,
        p2stateno: -1,
        ..Default::default()
    }
}

fn teams(n: usize) -> Match {
    let mut m = swarm_match(2, 6, 12);
    m.enable_factions(n);
    m
}

fn foes(m: &Match) -> Vec<usize> {
    (0..m.fighters.len())
        .filter(|&i| !m.fighters[i].is_helper && m.fighters[i].side == 1)
        .collect()
}

#[test]
fn two_teams_keep_the_classic_sides() {
    let m = teams(2);
    assert_eq!(m.arena_teams(), 2);
    assert!(m.roots().all(|f| f.faction == f.side));
}

#[test]
fn rivals_split_evenly_and_the_squad_stays_team_zero() {
    let m = teams(4);
    assert_eq!(m.arena_teams(), 4);
    assert!(m.roots().filter(|f| f.side == 0).all(|f| f.faction == 0));
    assert_eq!(m.team_standing(), [2, 2, 2, 2]);
    assert_eq!(teams(9).arena_teams(), ARENA_MAX_TEAMS);
}

#[test]
fn rival_teams_hit_each_other_but_not_their_own() {
    let m = teams(3);
    let f = foes(&m);
    let (a, mate, rival) = (f[0], f[2], f[1]);
    assert_eq!(m.fighters[a].faction, m.fighters[mate].faction);
    assert_ne!(m.fighters[a].faction, m.fighters[rival].faction);
    let side = m.fighters[a].faction;
    assert!(m.can_be_hit(rival, &hit(), side, 0));
    assert!(!m.can_be_hit(mate, &hit(), side, 0));
}

#[test]
fn rivals_target_the_nearest_other_team() {
    let mut m = teams(3);
    let f = foes(&m);
    let (a, rival) = (f[0], f[1]);
    for i in 0..m.fighters.len() {
        m.fighters[i].pos.x = 3000.0 + i as f32 * 400.0;
    }
    m.fighters[a].pos.x = 0.0;
    m.fighters[rival].pos.x = 60.0;
    assert_eq!(m.enemy(a, 0), Some(rival));
}

#[test]
fn nobody_waits_for_a_duel_with_three_teams() {
    let mut m = teams(3);
    ticks(&mut m, 2);
    assert!(foes(&m).into_iter().all(|i| !m.arena_waits(i)));
    assert_eq!(m.duel_partner(0), None);
}

#[test]
fn a_downed_rival_counts_toward_the_swarm() {
    let mut m = teams(3);
    let f = foes(&m);
    m.fighters[f[1]].life = 0.0;
    ticks(&mut m, 2);
    assert_eq!(m.swarm.as_ref().map(|s| s.kills), Some(1));
    assert_eq!(m.team_standing()[2], 2);
}
