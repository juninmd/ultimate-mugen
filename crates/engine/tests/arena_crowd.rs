use crate::support;
use crate::support::fighters::compiled;
use crate::swarm::swarm_match;

use support::{mugen_char, ticks};
use ume_engine::ai::Ai;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::fighter::HitDefData;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{Event, Match};

const PLAYER: usize = 0;

fn native_arena(foes: usize) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(compiled("kaito"), 0, 0, 1);
    for _ in 0..foes {
        m.add_player(compiled("shion"), 1, 0, 2);
    }
    m.team_simul = true;
    m.start_round();
    m.enable_power_arena();
    m.enable_swarm(foes as u32);
    while m.round_state != 2 {
        hold(&mut m, 0, 1);
    }
    m
}

fn hold(m: &mut Match, bits: u32, n: usize) {
    let mut inputs = vec![0; m.root_indices().len()];
    inputs[PLAYER] = bits | k::PILOT;
    for _ in 0..n {
        m.tick(&inputs);
    }
}

fn place(m: &mut Match, i: usize, x: f32) {
    m.fighters[i].pos.x = x;
    m.fighters[i].pos.y = 0.0;
    m.fighters[i].ground_level = 0.0;
}

fn surrounded() -> Match {
    let mut m = native_arena(2);
    place(&mut m, PLAYER, 0.0);
    place(&mut m, 1, 60.0);
    place(&mut m, 2, -200.0);
    hold(&mut m, 0, 4);
    assert_eq!(
        m.fighters[PLAYER].facing, 1.0,
        "faces the closest foe first"
    );
    m
}

fn mid_hit() -> HitDefData {
    HitDefData {
        guardflag: "MA".into(),
        ..Default::default()
    }
}

fn blocks(m: &mut Match) -> bool {
    m.apply_hit(1, PLAYER, &mid_hit(), (0.0, 0.0), None);
    m.fighters[PLAYER].ghv.guarded
}

#[test]
fn a_transformation_never_freezes_the_arena() {
    for (who, foes) in [(PLAYER, 1), (PLAYER, 4), (1, 4)] {
        let mut m = native_arena(foes);
        m.fighters[who].power = m.fighters[who].power_max;
        m.events.clear();
        assert!(m.try_transform(who), "fighter {who} transforms");
        assert!(m
            .events
            .iter()
            .any(|e| matches!(e, Event::Transform { .. })));
        assert!(m.pause.is_none(), "{foes} foes: the fight stopped");
        let bystander = 1 - who.min(1);
        let before = m.fighters[bystander].state_time;
        hold(&mut m, 0, 5);
        assert!(m.fighters[bystander].state_time > before);
        assert!(
            m.fighters[who].unhittable > 0
                || m.fighters[who].not_hit_by.iter().flatten().count() > 0
        );
        hold(&mut m, 0, 70);
        assert!(m.fighters[who].ctrl, "control comes back after the flare");
    }
}

#[test]
fn a_super_does_not_freeze_an_arena_duel() {
    const CNS: &str = "
[Statedef 250]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 250, super]
type = SuperPause
trigger1 = Time = 0
time = 20
anim = -1
";
    let fighter = mugen_char("caster", CNS);
    let mut m = support::duel(fighter.clone(), fighter);
    m.enable_power_arena();
    support::enter(&mut m, 0, 250);
    m.tick(&[0, 0]);
    assert!(m.pause.is_none());
}

#[test]
fn walking_away_does_not_guard_but_the_guard_button_and_a_low_guard_do() {
    let mut m = surrounded();
    hold(&mut m, k::L, 3);
    assert_eq!(
        m.fighters[PLAYER].facing, 1.0,
        "a short step back keeps the facing"
    );
    assert!(
        !blocks(&mut m),
        "holding back must not block for a human in the arena"
    );

    let mut m = surrounded();
    hold(&mut m, k::GUARD, 3);
    assert!(blocks(&mut m), "the guard button blocks");

    let mut m = surrounded();
    hold(&mut m, k::L | k::D, 14);
    assert_eq!(
        m.fighters[PLAYER].facing, 1.0,
        "a crouching guard never turns around"
    );
    assert!(
        blocks(&mut m),
        "down and back still blocks without the extra button"
    );
}

#[test]
fn the_cpu_still_blocks_by_holding_back() {
    let mut m = native_arena(1);
    place(&mut m, PLAYER, 0.0);
    place(&mut m, 1, 60.0);
    for _ in 0..4 {
        m.tick(&[k::PILOT, k::R]);
    }
    m.apply_hit(PLAYER, 1, &mid_hit(), (0.0, 0.0), None);
    assert!(m.fighters[1].ghv.guarded);
}

#[test]
fn holding_a_side_picks_the_foe_over_there_and_the_fight_moves_to_them() {
    let mut m = surrounded();
    assert_eq!(m.duel_partner(PLAYER), Some(1));
    hold(&mut m, k::L, 14);
    assert_eq!(m.fighters[PLAYER].facing, -1.0);
    assert_eq!(m.enemy(PLAYER, 0), Some(2));
    assert_eq!(
        m.duel_partner(PLAYER),
        Some(2),
        "the picked foe comes to fight"
    );
    assert!(m.arena_waits(1), "the other one steps back");
    let behind = m.fighters[PLAYER].pos.x + 30.0;
    place(&mut m, 1, behind);
    hold(&mut m, 0, 20);
    assert_eq!(
        m.fighters[PLAYER].facing, -1.0,
        "a closer foe behind does not steal the pick"
    );
    m.fighters[2].life = 0.0;
    m.fighters[2].alive = false;
    hold(&mut m, 0, 5);
    assert_eq!(
        m.fighters[PLAYER].facing, 1.0,
        "with the pick gone the closest foe is next"
    );
}

#[test]
fn a_side_with_nobody_keeps_the_current_foe() {
    let mut m = surrounded();
    place(&mut m, 2, 300.0);
    hold(&mut m, k::L, 30);
    assert_eq!(m.fighters[PLAYER].facing, 1.0);
}

#[test]
fn a_hundred_foes_fight_at_once_and_every_one_of_them_counts() {
    let mut m = swarm_match(1, 100, 100);
    let foes: Vec<usize> = m.root_indices().into_iter().skip(1).collect();
    assert_eq!(foes.len(), 100);
    assert!(foes
        .iter()
        .all(|&i| m.fighters[i].pos.x.abs() < m.arena_half));
    let last = foes[99];
    let x = m.fighters[last].pos.x;
    place(&mut m, PLAYER, x - 20.0);
    ticks(&mut m, 2);
    assert_eq!(
        m.enemy(PLAYER, 0),
        Some(last),
        "the hundredth foe can be the closest one"
    );
    assert!((0..100).all(|n| m.enemy(PLAYER, n).is_some()));
    assert_eq!(m.enemy(PLAYER, 100), None);
    for &i in &foes[..99] {
        m.fighters[i].life = 0.0;
    }
    ticks(&mut m, 3);
    assert_eq!(m.round_state, 2, "one foe is still standing");
    assert_eq!(m.swarm.as_ref().unwrap().remaining(), 1);
    m.fighters[last].life = 0.0;
    ticks(&mut m, 3);
    assert_eq!(m.winner_side, 0);
}

#[test]
fn a_big_horde_waits_in_rings_instead_of_one_pile() {
    let mut m = swarm_match(1, 60, 100);
    place(&mut m, PLAYER, 0.0);
    let foes: Vec<usize> = m.root_indices().into_iter().skip(1).collect();
    for &i in &foes {
        place(&mut m, i, 900.0);
    }
    place(&mut m, foes[0], 100.0);
    ticks(&mut m, 1);
    let near = Ai::new(4, 3).poll(&m, foes[1]) & (k::L | k::R);
    let far = Ai::new(4, 3).poll(&m, foes[59]) & (k::L | k::R);
    assert_eq!(near, k::L, "the first ring closes in");
    assert_eq!(far, k::R, "the last ring keeps its distance");
}
