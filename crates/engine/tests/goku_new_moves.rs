use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

const LIFE: f32 = 100_000.0;
const HALF: f32 = 554.0 * 5.0;
const HURT_BY_HAND: &str = "
[Statedef 200]
type = S
movetype = A
physics = S
velset = 0,0
anim = 200

[State 200, Punch]
type = HitDef
trigger1 = Time = 1
attr = S, NA
damage = 50
hitflag = MAF
guardflag = MA
ground.velocity = -4

[State 200, End]
type = ChangeState
trigger1 = Time > 20
value = 0
ctrl = 1

[Statedef -2]

[State -2, Body Size]
type = Helper
trigger1 = !IsHelper && NumHelper(999999) = 0
id = 999999
stateno = 999999
pos = 0,0
postype = p1

[State -2, Body Size For The Helpers]
type = VarSet
trigger1 = IsHelper(999999)
fvar(16) = 1
";
const OVERLAYS: [&str; 7] = [
    include_str!("../../../assets/chars/scripts/goku_ssj4_meteor_kicks.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_ki_barrage.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_zanzoken_counter.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_meteor_rush.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_genki_dama.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_genki_dama_sphere.cns"),
    include_str!("../../../assets/chars/scripts/goku_ssj4_genki_dama_burst.cns"),
];
const COMMANDS: [(&str, &str); 10] = [
    ("genki_dama", "/y+z"),
    ("genki_hold", "/y+z"),
    ("meteor_kicks", "y"),
    ("meteor_rush", "x"),
    ("ki_barrage", "z"),
    ("ki_barrage", "/$D,y"),
    ("zanzoken_counter", "/$D,x"),
    ("hold_y", "/y"),
    ("hold_z", "/z"),
    ("holddown", "/$D"),
];

fn goku() -> Arc<ume_engine::chardef::CharDef> {
    let mut def = mugen_char("goku", &format!("{HURT_BY_HAND}\n{}", OVERLAYS.join("\n")));
    let d = Arc::get_mut(&mut def).unwrap();
    let sphere = [-400.0, -400.0, 400.0, 400.0];
    let strike = [0.0, -60.0, 60.0, 0.0];
    let bullet = [-10.0, -10.0, 10.0, 10.0];
    let attacks = [(3110, sphere), (3301, strike), (405, bullet), (3502, strike), (3601, strike), (3602, strike), (3603, strike)];
    for id in [47, 1300, 3100, 3101, 3110, 3300, 3301, 3302, 3400, 405, 410, 3500, 3501, 3502, 3600, 3601, 3602, 3603] {
        let attack: Vec<_> = attacks.iter().filter(|(strikes, _)| *strikes == id).map(|(_, area)| *area).collect();
        let endless = [3100, 3101, 3110, 3500].contains(&id);
        d.anims.insert(id, anim(id, vec![frame(if endless { -1 } else { 24 }, attack, vec![HURT])]));
    }
    d.commands = COMMANDS.iter().map(|(name, input)| parse_command(name, input, 10, 1)).collect();
    def
}

fn puncher() -> Arc<ume_engine::chardef::CharDef> {
    let mut def = mugen_char("foe", HURT_BY_HAND);
    Arc::get_mut(&mut def).unwrap().anims.insert(200, anim(200, vec![frame(-1, vec![[0.0, -60.0, 80.0, 0.0]], vec![HURT])]));
    def
}

fn fight(foe_at: f32, power: f32) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(goku(), 0, 0, 1);
    m.add_player(puncher(), 1, 0, 1);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    (m.fighters[0].pos.x, m.fighters[0].facing, m.fighters[0].power) = (0.0, 1.0, power);
    let foe = &mut m.fighters[1];
    (foe.pos.x, foe.facing, foe.life, foe.life_max) = (foe_at, -1.0, LIFE, LIFE);
    m
}

fn play(m: &mut Match, bits: u32, hold: usize, after: usize) -> f32 {
    for tick in 0..hold + after {
        m.tick(&[if tick < hold { bits } else { 0 }, 0]);
    }
    LIFE - m.fighters[1].life
}

#[test]
fn the_meteor_kicks_dive_on_the_foe_again_and_again() {
    let mut m = fight(140.0, 1000.0);
    let (mut dives, mut highest, mut last) = (0, 0.0f32, 0);
    for tick in 0..260 {
        m.tick(&[if tick < 3 { k::Y } else { 0 }, 0]);
        let f = &m.fighters[0];
        dives += usize::from(f.state_no == 3301 && last != 3301);
        (highest, last) = (highest.min(f.pos.y), f.state_no);
    }
    assert!(highest < -60.0, "he kicks from above ({highest})");
    assert_eq!(dives, 5, "one dive after the other, all aimed at the foe");
    assert!((m.fighters[0].power - 700.0).abs() < 60.0, "{}", m.fighters[0].power);
    assert!(m.fighters[1].life < LIFE - 100.0 && m.fighters[0].ctrl, "state {}", m.fighters[0].state_no);
}

#[test]
fn the_meteor_kicks_turn_to_a_foe_behind() {
    let mut m = fight(-140.0, 1000.0);
    assert!(play(&mut m, k::Y, 3, 200) > 100.0);
}

#[test]
fn the_ki_barrage_lasts_as_long_as_the_button_and_the_ki() {
    let damage = |hold| play(&mut fight(150.0, 3000.0), k::Z, hold, 90);
    let (short, long) = (damage(12), damage(80));
    assert!(short > 0.0 && long > short * 2.5, "{short} against {long}");
    let mut m = fight(150.0, 240.0);
    play(&mut m, k::Z, 200, 0);
    assert!(m.fighters[0].state_no != 3400 && m.fighters[0].power < 100.0, "without ki it stops");
}

#[test]
fn the_zanzoken_counter_answers_a_punch_and_is_open_when_nothing_comes() {
    let strike = |punch: bool| {
        let mut m = fight(50.0, 0.0);
        let own = m.fighters[1].def.clone();
        for tick in 0..90 {
            if punch && tick == 10 {
                m.change_state(1, 200, own.clone());
            }
            m.tick(&[if tick < 3 { k::D } else if tick < 6 { k::D | k::X } else { 0 }, 0]);
        }
        (LIFE - m.fighters[1].life, m.fighters[0].life_max - m.fighters[0].life)
    };
    let (dealt, taken) = strike(true);
    assert!(dealt > 0.0 && taken <= 0.0, "dealt {dealt}, took {taken}");
    assert_eq!(strike(false).0, 0.0);
}

#[test]
fn the_meteor_rush_starts_far_and_ends_with_a_smash() {
    let mut m = fight(190.0, 1000.0);
    let damage = play(&mut m, k::X, 3, 220);
    assert!(damage >= 140.0, "the flurry, the uppercut and the smash all land ({damage})");
    assert!(m.fighters[0].ctrl && (m.fighters[0].power - 500.0).abs() < 120.0, "{}", m.fighters[0].power);
}

#[test]
fn no_new_move_starts_without_ki() {
    for (bits, state) in [(k::Y, 3300), (k::X, 3600), (k::Z, 3400)] {
        let mut m = fight(140.0, 100.0);
        play(&mut m, bits, 3, 1);
        assert_ne!(m.fighters[0].state_no, state);
    }
}

fn sphere_radius(m: &Match) -> f32 {
    m.fighters.iter().find(|f| f.is_helper && f.helper_id == 3110).map_or(0.0, |sphere| sphere.fvars[0] as f32)
}

#[test]
fn a_genki_dama_held_with_all_the_ki_covers_the_whole_map() {
    let mut m = fight(140.0, 3000.0);
    m.enable_power_arena();
    m.arena_half = HALF;
    (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
    let mut radii = vec![];
    for _ in 0..4 {
        play(&mut m, k::Y | k::Z, 60, 0);
        radii.push(sphere_radius(&m));
    }
    assert!(radii.windows(2).all(|pair| pair[1] > pair[0] * 1.2), "{radii:?}");
    assert!(radii[3] * 2.0 > HALF * 2.0, "the sphere is wider than the map: {radii:?}");
    assert!(m.fighters[0].power < 100.0, "it takes all the ki");
}

#[test]
fn a_genki_dama_stops_growing_when_the_ki_ends() {
    let radius = |power: f32| {
        let mut m = fight(140.0, power);
        play(&mut m, k::Y | k::Z, 300, 0);
        sphere_radius(&m)
    };
    let (poor, rich) = (radius(1100.0), radius(3000.0));
    assert!(poor > 100.0 && rich > poor * 2.0, "{poor} against {rich}");
}

#[test]
fn a_full_genki_dama_hunts_the_nearest_foe_and_pays_for_all_the_ki() {
    let thrown = |foe: f32, hold: usize| {
        let mut m = fight(140.0, 3000.0);
        m.enable_power_arena();
        m.arena_half = HALF;
        (m.stage.bound_left, m.stage.bound_right) = (-HALF, HALF);
        (m.fighters[0].pos.x, m.fighters[1].pos.x) = (0.0, foe);
        play(&mut m, k::Y | k::Z, hold, 0);
        let mut nearest = f32::MAX;
        for _ in 0..200 {
            m.tick(&[0, 0]);
            if let Some(sphere) = m.fighters.iter().find(|f| f.is_helper && f.state_no == 3120) {
                nearest = nearest.min((sphere.pos.x - m.fighters[1].pos.x).abs());
            }
        }
        (LIFE - m.fighters[1].life, nearest)
    };
    let (half, full) = (thrown(1500.0, 130), thrown(1500.0, 240));
    assert!(full.0 > half.0 * 3.0, "the last ki is worth the wait: {} against {}", half.0, full.0);
    for foe in [1500.0, -2000.0] {
        let (_, gap) = thrown(foe, 240);
        assert!(gap < 40.0, "it flies to the foe at {foe}, it stopped {gap} away");
    }
}
