use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::commands::parse_command;
use ume_engine::input::k;
use ume_engine::loader::load_mugen_char;
use ume_engine::matchs::Match;
use ume_engine::super_jump::{reach, LONGEST, SHORTEST};
use ume_formats::vfs::{add_zip, find_char_defs, Vfs};

const TAP: usize = 6;

fn with(cns: &str, constants: &[(&str, f64)]) -> Arc<CharDef> {
    let mut def = Arc::try_unwrap(mugen_char("jumper", cns)).ok().unwrap();
    for id in [10, 11, 12, 40, 41, 42, 43, 47] {
        def.anims
            .insert(id, anim(id, vec![frame(3, vec![], vec![HURT])]));
    }
    def.commands = [
        ("holdfwd", "/$F"),
        ("holdback", "/$B"),
        ("holdup", "/$U"),
        ("holddown", "/$D"),
    ]
    .map(|(name, keys)| parse_command(name, keys, 1, 1))
    .into();
    def.constants.extend(
        constants
            .iter()
            .map(|(key, value)| (key.to_string(), *value)),
    );
    Arc::new(def)
}

fn wide_duel(def: Arc<CharDef>) -> Match {
    let mut m = duel(def.clone(), def);
    (m.stage.bound_left, m.stage.bound_right, m.view_w) = (-9000.0, 9000.0, 20000.0);
    m.fighters[0].pos.x = 0.0;
    m.fighters[1].pos.x = 5000.0;
    ticks(&mut m, 20);
    m
}

struct Leap {
    height: f32,
    distance: f32,
    soared: bool,
    states: Vec<i32>,
}

fn leap(def: &Arc<CharDef>, keys: &[(u32, usize)]) -> Leap {
    let mut m = wide_duel(def.clone());
    let from = m.fighters[0].pos;
    let mut out = Leap {
        height: 0.0,
        distance: 0.0,
        soared: false,
        states: vec![],
    };
    let held = keys
        .iter()
        .flat_map(|&(bits, n)| std::iter::repeat_n(bits, n))
        .chain(std::iter::repeat_n(0, 500));
    for bits in held {
        m.tick(&[bits, 0]);
        let f = &m.fighters[0];
        out.height = out.height.max(from.y - f.pos.y);
        out.soared |= f.super_jumping();
        if out.states.last() != Some(&f.state_no) {
            out.states.push(f.state_no);
        }
        if out.height > 0.0 && f.pos.y >= from.y {
            break;
        }
        out.distance = f.pos.x - from.x;
    }
    out
}

fn near(got: f32, want: f32, slack: f32) -> bool {
    (got / want - 1.0).abs() < slack
}

fn kung_fu_man() -> Arc<CharDef> {
    let mut vfs = Vfs::new();
    add_zip(
        &mut vfs,
        include_bytes!("../../../assets/mugen/elecbyte.zip"),
        "",
    )
    .unwrap();
    let path = find_char_defs(&vfs).into_iter().next().unwrap();
    Arc::new(load_mugen_char(&vfs, &path, 1, false).unwrap())
}

#[test]
fn the_reach_grows_from_three_to_ten_times_with_the_strength() {
    let of =
        |attack: f64, life: f64| reach(&with("", &[("data.attack", attack), ("data.life", life)]));
    assert_eq!(of(40.0, 900.0), SHORTEST);
    assert_eq!(of(200.0, 1000.0), LONGEST);
    assert_eq!(of(300.0, 3000.0), LONGEST);
    assert!(of(80.0, 1000.0) < of(100.0, 1000.0) && of(100.0, 1000.0) < of(100.0, 1300.0));
}

#[test]
fn down_then_up_multiplies_the_height_and_the_distance_of_the_jump() {
    for attack in [50.0, 100.0, 200.0] {
        let def = with("", &[("data.attack", attack)]);
        let times = reach(&def);
        let (plain, ahead) = (
            leap(&def, &[(k::U, TAP)]),
            leap(&def, &[(k::U | k::R, TAP)]),
        );
        let (up, far) = (
            leap(&def, &[(k::D, TAP), (k::U, TAP)]),
            leap(&def, &[(k::D, TAP), (k::U | k::R, TAP)]),
        );
        assert!(!plain.soared && !ahead.soared && up.soared && far.soared);
        assert!(
            near(up.height, plain.height * times, 0.1),
            "{times}x of {} is not {}",
            plain.height,
            up.height
        );
        assert!(
            near(far.distance, ahead.distance * times, 0.15),
            "{times}x of {} is not {}",
            ahead.distance,
            far.distance
        );
    }
}

#[test]
fn kung_fu_man_super_jumps_without_a_line_of_script_for_it() {
    let def = kung_fu_man();
    let (plain, up) = (
        leap(&def, &[(k::U, TAP)]),
        leap(&def, &[(k::D, TAP), (k::U, TAP)]),
    );
    assert!(
        near(up.height, plain.height * reach(&def), 0.1),
        "{} from {}",
        up.height,
        plain.height
    );
}

#[test]
fn a_slow_second_press_and_a_held_up_are_plain_jumps() {
    let def = with("", &[]);
    assert!(!leap(&def, &[(k::D, TAP), (0, 24), (k::U, TAP)]).soared);
    assert!(!leap(&def, &[(k::U, 30)]).soared);
}

#[test]
fn a_move_on_down_up_and_a_button_still_comes_out_and_the_super_jump_too() {
    let rising = "
[Statedef 800]
type = S
movetype = A
physics = S
ctrl = 0

[Statedef -1]

[State -1, rise]
type = ChangeState
value = 800
triggerall = StateType != A
trigger1 = Command = \"rise\"
";
    let mut def = Arc::try_unwrap(with(rising, &[])).ok().unwrap();
    def.commands.push(parse_command("rise", "~D, U, x", 20, 1));
    let def = Arc::new(def);
    let attack = leap(&def, &[(k::D, 3), (k::U, 3), (0, 2), (k::X, 3)]);
    assert!(
        attack.states.contains(&800) && !attack.soared,
        "{:?}",
        attack.states
    );
    assert!(leap(&def, &[(k::D, 3), (k::U, 3)]).soared);
    assert!(leap(&def, &[(k::D, 30), (k::U, 10)]).soared);
}

#[test]
fn a_super_jump_the_author_wrote_keeps_its_state_and_gains_the_reach() {
    let own = "
[Statedef 700]
type = A
physics = A
velset = 0, -11
anim = 0

[State 700, land]
type = ChangeState
trigger1 = Vel Y > 0 && Pos Y >= 0
value = 0

[Statedef -1]

[State -1, super jump]
type = ChangeState
value = 700
trigger1 = Command = \"holdup\" && StateType = C
";
    let def = with(own, &[]);
    let (plain, up) = (
        leap(&with("", &[]), &[(k::U, TAP)]),
        leap(&def, &[(k::D, TAP), (k::U, TAP)]),
    );
    assert!(up.states.contains(&700), "{:?}", up.states);
    assert!(
        near(up.height, plain.height * reach(&def), 0.12),
        "{} from {}",
        up.height,
        plain.height
    );
}

#[test]
fn the_camera_goes_up_with_the_jumper_and_comes_back() {
    let mut m = duel(kung_fu_man(), kung_fu_man());
    let resting = m.view_top();
    let mut highest = 0.0f32;
    for t in 0..260 {
        m.tick(&[
            if t < TAP {
                k::D
            } else if t < TAP * 2 {
                k::U
            } else {
                0
            },
            0,
        ]);
        let f = &m.fighters[0];
        highest = highest.max(m.sky_lift);
        let feet = f.pos.y - m.view_top() + m.stage.zoffset;
        assert!(
            feet > 0.0 && feet <= m.view_h,
            "tick {t}: feet at {feet} of {}",
            m.view_h
        );
    }
    assert!(highest > m.view_h, "went up only {highest}");
    assert_eq!(m.sky_lift, 0.0);
    assert!((m.view_top() - resting).abs() < 0.01);
}

#[test]
fn a_hit_ends_the_climb() {
    let mut m = wide_duel(with("", &[]));
    for bits in [k::D, k::U] {
        (0..TAP).for_each(|_| m.tick(&[bits, 0]));
    }
    assert!(m.fighters[0].super_jump_climbing());
    enter(&mut m, 0, 5030);
    m.fighters[0].move_type = 'H';
    m.fighters[0].vel.y = -2.0;
    m.tick(&[0, 0]);
    assert!(!m.fighters[0].super_jump_climbing());
    let y = m.fighters[0].pos.y;
    ticks(&mut m, 12);
    assert!(
        m.fighters[0].pos.y > y - 40.0,
        "kept climbing to {}",
        m.fighters[0].pos.y
    );
}

#[test]
fn a_shot_fired_from_the_top_of_a_super_jump_lives() {
    let shooter = "
[Statedef 1000]
type = A
movetype = A
physics = N
anim = 0

[State 1000, shot]
type = Projectile
trigger1 = Time = 0
projanim = 1000
velocity = 1
attr = A, SP
damage = 10
";
    let mut m = wide_duel(with(shooter, &[]));
    for bits in [k::D, k::U] {
        (0..TAP).for_each(|_| m.tick(&[bits, 0]));
    }
    while m.fighters[0].super_jump_climbing() {
        m.tick(&[0, 0]);
    }
    assert!(m.fighters[0].pos.y < -300.0, "only {}", m.fighters[0].pos.y);
    enter(&mut m, 0, 1000);
    ticks(&mut m, 10);
    assert_eq!(m.projectiles.len(), 1);
}

#[test]
fn in_the_3d_arena_down_then_the_jump_button_springs() {
    let height = |keys: &[u32]| {
        let mut m = duel(with("", &[]), with("", &[]));
        m.enable_ring3d();
        ticks(&mut m, 10);
        let mut top = 0.0f32;
        for bits in keys
            .iter()
            .flat_map(|&bits| std::iter::repeat_n(bits, TAP))
            .chain(std::iter::repeat_n(0, 200))
        {
            m.tick(&[bits | k::MOTION, 0]);
            top = top.max(-m.fighters[0].pos.y);
        }
        top
    };
    let (plain, up) = (height(&[k::JUMP]), height(&[k::D, k::JUMP]));
    assert!(
        plain > 20.0 && near(up, plain * reach(&with("", &[])), 0.12),
        "{up} from {plain}"
    );
}
