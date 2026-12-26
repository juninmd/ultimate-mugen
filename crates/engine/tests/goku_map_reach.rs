use crate::support;
use std::sync::Arc;
use support::goku::BODY;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;

const FIRE: &str = "
[Statedef 1801]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 1801, Beam]
type = Helper
trigger1 = Time = 0
id = 1850
stateno = 1850
pos = 0,0
postype = p1

[Statedef 400]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 400, Blast]
type = Helper
trigger1 = Time = 0
id = 405
stateno = 405
pos = 40,-30
postype = p1
size.xscale = .2
size.yscale = .2

[Statedef 1100]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 1100, Light]
type = Helper
trigger1 = Time = 0
id = 1150
stateno = 1150
pos = 10,-25
postype = p1

[Statedef 410]
type = S

[State 410, End]
type = DestroySelf
trigger1 = Time = 1

[Statedef 1160]
type = S

[State 1160, End]
type = DestroySelf
trigger1 = Time = 150
";

const HALF: f32 = 554.0 * 5.0;

const OVERLAYS: [&str; 5] = [
    include_str!("../../../assets/chars/scripts/goku_ssj4_beam_kinds.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_beam_muzzle.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_beam_stream.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_ki_blast.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_taiyoken.cns"),
];

fn goku() -> Arc<CharDef> {
    let mut d = mugen_char("goku", &format!("{FIRE}\n{BODY}\n{}", OVERLAYS.join("\n")));
    let def = Arc::get_mut(&mut d).unwrap();
    for (id, boxes) in [
        (1490, vec![]),
        (1492, vec![[0.0, -36.0, 512.0, 56.0]]),
        (1496, vec![]),
        (405, vec![[-5.0, -5.0, 7.0, 5.0]]),
        (1150, vec![[-48.0, -45.0, 49.0, 52.0]]),
    ] {
        def.anims
            .insert(id, anim(id, vec![frame(-1, boxes, vec![])]));
    }
    d
}

fn arena(foes: &[(f32, f32)]) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(goku(), 0, 0, 1);
    for k in 0..foes.len() {
        m.add_player(mugen_char(&format!("foe{k}"), ""), 1, 0, 1);
    }
    m.enable_power_arena();
    m.arena_half = HALF;
    (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
    m.start_round();
    let idle = vec![0; foes.len() + 1];
    while m.round_state != 2 {
        m.tick(&idle);
    }
    m.fighters[0].pos.x = -m.arena_half + 300.0;
    m.fighters[0].facing = 1.0;
    let x = m.fighters[0].pos.x;
    for (f, (gap, y)) in m.fighters[1..].iter_mut().zip(foes) {
        f.pos.x = x + gap;
        f.pos.y = *y;
        f.ground_level = *y;
    }
    m
}

fn play(m: &mut Match, state: i32, n: usize) {
    let idle = vec![0; m.roots().count()];
    enter(m, 0, state);
    for _ in 0..n {
        m.tick(&idle);
    }
}

fn wounded(m: &Match) -> usize {
    m.roots()
        .filter(|f| f.side == 1 && f.life < f.life_max)
        .count()
}

#[test]
fn kamehameha_crosses_the_whole_arena() {
    let far = HALF * 2.0 - 600.0;
    let mut m = arena(&[(far, 0.0)]);
    play(&mut m, 1801, 40);
    assert_eq!(
        wounded(&m),
        1,
        "a foe {far} px away is still inside the beam"
    );
}

#[test]
fn kamehameha_hits_a_foe_touching_the_hands() {
    let mut m = duel(goku(), mugen_char("foe", ""));
    face_off(&mut m, 40.0);
    enter(&mut m, 0, 1801);
    ticks(&mut m, 12);
    assert!(
        m.fighters[1].life < m.fighters[1].life_max,
        "the beam has no blind spot next to its owner"
    );
}

#[test]
fn kamehameha_hits_everyone_lined_up_in_the_same_tick() {
    let line: Vec<(f32, f32)> = (1..=14).map(|k| (k as f32 * 120.0, 0.0)).collect();
    let mut m = arena(&line);
    play(&mut m, 1801, 40);
    assert_eq!(wounded(&m), line.len(), "no foe in the line is skipped");
}

#[test]
fn ki_blast_climbs_to_a_foe_on_a_platform() {
    let mut m = arena(&[(700.0, -102.0)]);
    play(&mut m, 400, 60);
    assert_eq!(
        wounded(&m),
        1,
        "the blast is aimed at the foe's height above the arena floor"
    );
}

#[test]
fn taiyoken_stuns_foes_far_outside_the_screen() {
    let mut m = arena(&[(200.0, 0.0), (2400.0, -102.0)]);
    play(&mut m, 1100, 20);
    assert!(
        m.roots()
            .filter(|f| f.side == 1)
            .all(|f| f.move_type == 'H'),
        "the light reaches the whole map"
    );
}
