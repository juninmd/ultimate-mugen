use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

const HALF: f32 = 554.0 * 5.0;
const LIFE: f32 = 1_000_000.0;
const BODY_SIZE: &str = "
[Statedef -2]

[State -2, Body Size]
type = Helper
trigger1 = !IsHelper && NumHelper(999999) = 0
id = 999999
stateno = 999999
pos = 0,0
postype = p1
";
const OVERLAYS: [&str; 6] = [
    include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_genki_dama.cns"),
    include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_genki_dama_sphere.cns"),
    include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_genki_dama_burst.cns"),
    include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_dragon_fist.cns"),
    include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_dragon_fist_finish.cns"),
    include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_size_and_power.cns"),
];
const GENKI_DAMA: u32 = k::Y | k::Z;
const DRAGON_FIST: u32 = k::X | k::Z;

fn arena(foe_at: (f32, f32), power: f32) -> Match {
    let mut d = mugen_char("goku", &format!("{BODY_SIZE}\n{}", OVERLAYS.join("\n")));
    let def = Arc::get_mut(&mut d).unwrap();
    let sphere = [-400.0, -400.0, 400.0, 400.0];
    let fist = [0.0, -60.0, 60.0, 0.0];
    for (id, attack) in [
        (3100, None),
        (3101, None),
        (3110, Some(sphere)),
        (3200, None),
        (3201, Some(fist)),
        (3202, Some(fist)),
        (3210, None),
    ] {
        def.anims.insert(
            id,
            anim(
                id,
                vec![frame(-1, attack.into_iter().collect(), vec![HURT])],
            ),
        );
    }
    def.commands = [
        ("genki_dama", "/y+z"),
        ("genki_hold", "/y+z"),
        ("dragon_fist", "/x+z"),
        ("hold_y", "/y"),
        ("hold_z", "/z"),
    ]
    .iter()
    .map(|(name, input)| parse_command(name, input, 1, 1))
    .collect();
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(d, 0, 0, 1);
    m.add_player(mugen_char("foe", ""), 1, 0, 1);
    m.enable_power_arena();
    m.arena_half = HALF;
    (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    let foe = &mut m.fighters[1];
    (foe.pos.x, foe.pos.y, foe.ground_level) = (foe_at.0, foe_at.1, foe_at.1);
    (foe.life, foe.life_max) = (LIFE, LIFE);
    let goku = &mut m.fighters[0];
    (goku.pos.x, goku.facing, goku.power) = (0.0, 1.0, power);
    m
}

fn play(m: &mut Match, bits: u32, hold: usize, after: usize) -> f32 {
    for t in 0..hold + after {
        m.tick(&[if t < hold { bits } else { 0 }, 0]);
    }
    LIFE - m.fighters[1].life
}

fn spheres(m: &Match) -> usize {
    m.fighters
        .iter()
        .filter(|f| f.is_helper && f.helper_id == 3110 && f.alive)
        .count()
}

#[test]
fn the_longer_the_genki_dama_gathers_energy_the_harder_it_hits() {
    let damage = |hold| play(&mut arena((400.0, 0.0), 3000.0), GENKI_DAMA, hold, 260);
    let (quick, full) = (damage(35), damage(185));
    assert!(quick >= 600.0, "even a quick one must hurt, got {quick}");
    assert!(
        full >= quick * 2.0,
        "holding must pay off: {quick} against {full}"
    );
}

#[test]
fn both_new_powers_reach_a_foe_on_a_far_platform() {
    for (bits, hold) in [(GENKI_DAMA, 40), (DRAGON_FIST, 2)] {
        for at in [(2000.0, 0.0), (-2000.0, 0.0), (600.0, -102.0)] {
            let damage = play(&mut arena(at, 3000.0), bits, hold, 400);
            assert!(damage > 600.0, "{bits} at {at:?} did {damage}");
        }
    }
}

#[test]
fn a_hit_while_he_gathers_energy_makes_the_sphere_vanish() {
    let mut m = arena((400.0, 0.0), 3000.0);
    play(&mut m, GENKI_DAMA, 60, 0);
    assert_eq!(spheres(&m), 1);
    let own = m.fighters[0].def.clone();
    m.change_state(0, 5050, own);
    assert_eq!(play(&mut m, 0, 0, 200), 0.0);
    assert_eq!(spheres(&m), 0);
}

#[test]
fn they_cost_a_bar_each_and_do_not_start_without_it() {
    for (bits, state) in [(GENKI_DAMA, 3100), (DRAGON_FIST, 3200)] {
        let mut broke = arena((400.0, 0.0), 900.0);
        play(&mut broke, bits, 3, 0);
        assert_ne!(broke.fighters[0].state_no, state);
        let mut ready = arena((400.0, 0.0), 1500.0);
        play(&mut ready, bits, 3, 0);
        assert_eq!(
            (ready.fighters[0].state_no, ready.fighters[0].power),
            (state, 500.0)
        );
    }
}

#[test]
fn every_hit_is_four_times_stronger_and_each_transformation_adds_to_it() {
    let mut m = arena((400.0, 0.0), 0.0);
    for (form, full_power, expected) in
        [(0, 0.0, 4.0), (0, 0.5, 6.0), (1, 0.0, 5.2), (2, 0.0, 6.76)]
    {
        m.fighters[0].form = form;
        m.fighters[0].fvars[3] = full_power;
        m.tick(&[0, 0]);
        let got = m.fighters[0].attack_mul;
        assert!(
            (got - expected).abs() < 0.01,
            "form {form}: {got} instead of {expected}"
        );
    }
}
