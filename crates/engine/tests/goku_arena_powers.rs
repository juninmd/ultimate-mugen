use crate::support;
use std::sync::Arc;
use support::goku::BODY;
use support::*;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

const LIFE: f32 = 1_000_000.0;
const OVERLAYS: [&str; 6] = [
    include_str!("../../../assets/chars/scripts/goku_ssj4_genki_dama.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_genki_dama_sphere.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_genki_dama_burst.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_dragon_fist.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_dragon_fist_finish.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_size_and_power.cns"),
];
const SPAM: &str = "
[Statedef -2]
[State -2, Shot]
type = Projectile
trigger1 = 1
projanim = 0
projremovetime = -1
projremove = 0
velocity = 0,0

[State -2, Fx]
type = Explod
trigger1 = 1
anim = 0
removetime = -1

[State -2, Helper]
type = Helper
trigger1 = 1
id = 77
stateno = 0
pos = 0,0
postype = p1
";

fn goku() -> Arc<ume_engine::chardef::CharDef> {
    let mut d = mugen_char("goku", &format!("{BODY}\n{}", OVERLAYS.join("\n")));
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
        ("holddown", "/$D"),
    ]
    .iter()
    .map(|(name, input)| parse_command(name, input, 1, 1))
    .collect();
    d
}

fn arena() -> (Match, usize) {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(goku(), 0, 0, 1);
    m.add_player(mugen_char("target", ""), 1, 0, 2);
    for _ in 0..99 {
        m.add_player(mugen_char("spam", SPAM), 1, 0, 2);
    }
    m.team_simul = true;
    m.start_round();
    m.enable_power_arena();
    m.enable_swarm(100);
    let idle = vec![0u32; m.root_indices().len()];
    while m.round_state != 2 {
        m.tick(&idle);
    }
    for f in m.fighters.iter_mut().skip(2).filter(|f| !f.is_helper) {
        (f.pos.x, f.pos.y, f.ground_level) = (-180.0, 0.0, 0.0);
    }
    let target = 1;
    {
        let t = &mut m.fighters[target];
        (
            t.pos.x,
            t.pos.y,
            t.ground_level,
            t.life,
            t.life_max,
            t.unhittable,
        ) = (100.0, 0.0, 0.0, LIFE, LIFE, 0);
    }
    let goku = &mut m.fighters[0];
    (goku.pos.x, goku.facing, goku.power) = (0.0, 1.0, 3000.0);
    (m, target)
}

fn play(m: &mut Match, bits: u32, hold: usize, after: usize) {
    let mut inputs = vec![0u32; m.root_indices().len()];
    inputs[0] = bits | k::PILOT;
    for tick in 0..hold + after {
        inputs[0] = if tick < hold {
            bits | k::PILOT
        } else {
            k::PILOT
        };
        m.tick(&inputs);
    }
}

fn sphere_helpers(m: &Match) -> usize {
    m.fighters
        .iter()
        .filter(|f| f.is_helper && f.helper_id == 3110 && f.root == m.fighters[0].id && f.alive)
        .count()
}

#[test]
fn goku_powers_spawn_and_hit_in_a_hundred_fighter_arena() {
    let (mut m, target) = arena();
    play(&mut m, k::Y | k::Z, 60, 0);
    assert_eq!(m.fighters[0].state_no, 3100);
    assert!(
        m.fighters[0].power <= 2000.0,
        "Genki Dama spent its meter: {}",
        m.fighters[0].power
    );
    assert_eq!(
        sphere_helpers(&m),
        1,
        "the sphere helper was starved by the crowd"
    );
    let before = m.fighters[target].life;
    play(&mut m, 0, 0, 180);
    assert!(
        m.fighters[target].life < before,
        "the Genki Dama did not connect in the crowded arena"
    );
}

#[test]
fn dragon_fist_helper_also_reaches_a_foe_in_the_crowd() {
    let (mut m, target) = arena();
    let before = m.fighters[target].life;
    play(&mut m, k::X | k::Z, 2, 220);
    assert!(m.fighters[0].power <= 2000.0);
    assert!(
        m.fighters[target].life < before,
        "Dragon Fist was starved or missed"
    );
}
