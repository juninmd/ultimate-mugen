use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

const HALF: f32 = 554.0 * 5.0;
const TELEPORT: &str = include_str!("../../../assets/chars/scripts/goku_ssj4_ki_teleport.cns");
const ROUTE: &str = "
[Statedef -1]

[State -1, Ki Teleport]
type = ChangeState
value = 1350
triggerall = command = \"ki_teleport\"
trigger1 = Ctrl
";

struct Jump {
    dx: f32,
    dy: f32,
    x: f32,
}

fn arena(x: f32, y: f32) -> Match {
    let mut d = mugen_char("goku", &format!("{ROUTE}\n{TELEPORT}"));
    let def = Arc::get_mut(&mut d).unwrap();
    def.anims.insert(
        1300,
        anim(1300, (0..7).map(|_| frame(5, vec![], vec![HURT])).collect()),
    );
    def.commands = [
        ("ki_teleport", "/x+y"),
        ("hold_x", "/x"),
        ("hold_y", "/y"),
        ("holdfwd", "/$F"),
        ("holdback", "/$B"),
        ("holdup", "/$U"),
        ("holddown", "/$D"),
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
    m.fighters[1].pos.x = HALF - 100.0;
    let f = &mut m.fighters[0];
    (f.pos.x, f.pos.y, f.ground_level, f.facing) = (x, y, y, 1.0);
    f.power = 0.0;
    m
}

const AIM: u32 = k::X | k::Y | k::PILOT;

fn ghost(m: &Match) -> (f32, f32) {
    let shadow = m
        .explods
        .iter()
        .find(|e| e.id == 1351)
        .expect("the landing shadow is on screen");
    (shadow.bind_off.x, shadow.bind_off.y)
}

fn aim(m: &mut Match, direction: u32, ticks: usize) {
    for _ in 0..ticks {
        m.tick(&[AIM | direction, 0]);
    }
}

fn release(m: &mut Match) -> usize {
    for tick in 1..30 {
        m.tick(&[k::PILOT, 0]);
        if m.fighters[0].ctrl {
            return tick;
        }
    }
    panic!("letting go never gave the control back");
}

fn teleport(at: (f32, f32), direction: u32, hold: usize) -> Jump {
    let mut m = arena(at.0, at.1);
    aim(&mut m, 0, 1);
    aim(&mut m, direction, hold - 1);
    assert_eq!(
        m.fighters[0].state_no, 1350,
        "he keeps aiming while both buttons are held"
    );
    for _ in 0..30 {
        m.tick(&[k::PILOT, 0]);
        let f = &m.fighters[0];
        if f.state_no == 1351 && f.state_time == 3 {
            return Jump {
                dx: f.pos.x - at.0,
                dy: f.pos.y - at.1,
                x: f.pos.x,
            };
        }
    }
    panic!("letting go never teleported");
}

#[test]
fn a_tap_takes_him_one_step_and_gives_the_control_back_at_once() {
    let mut m = arena(0.0, 0.0);
    aim(&mut m, k::L, 2);
    let ticks = release(&mut m);
    assert!(ticks <= 8, "free again after {ticks} ticks");
    let x = m.fighters[0].pos.x;
    assert!((-100.0..=-60.0).contains(&x), "one step back, not {x}");
}

#[test]
fn a_longer_push_goes_farther_even_with_an_empty_meter() {
    let reach: Vec<f32> = [5, 15, 30, 60]
        .iter()
        .map(|&t| teleport((0.0, 0.0), k::R, t).dx)
        .collect();
    for w in reach.windows(2) {
        assert!(w[1] > w[0] * 1.5, "{} then {}", w[0], w[1]);
    }
    assert!(
        (300.0..700.0).contains(&reach[2]),
        "half a second stays within a screen or so: {}",
        reach[2]
    );
}

#[test]
fn the_landing_spot_stops_and_turns_back_with_the_direction() {
    let mut m = arena(0.0, 0.0);
    aim(&mut m, k::R, 30);
    let stopped = ghost(&m);
    aim(&mut m, 0, 60);
    assert_eq!(
        ghost(&m),
        stopped,
        "holding only the buttons leaves the spot where it is"
    );
    aim(&mut m, k::L, 10);
    let back = ghost(&m);
    assert!(
        back.0 < stopped.0 - 40.0 && back.0 > 0.0,
        "{} then {}",
        stopped.0,
        back.0
    );
    aim(&mut m, k::U, 10);
    let raised = ghost(&m);
    assert!(raised.1 < -40.0 && raised.0 == back.0, "{raised:?}");
    release(&mut m);
    assert!(
        (m.fighters[0].pos.x - raised.0).abs() < 1.0,
        "he appears where the shadow was"
    );
}

#[test]
fn the_landing_spot_targets_the_full_arena_and_the_camera_zooms_out() {
    for direction in [k::R, k::L, k::U, k::R | k::U] {
        let mut m = arena(0.0, 0.0);
        for tick in 0..110 {
            aim(&mut m, direction, 1);
            if tick < 2 {
                continue;
            }
            let (x, y) = ghost(&m);
            let world_x = m.fighters[0].pos.x + x * m.fighters[0].facing;
            assert!(
                world_x >= -HALF && world_x <= HALF,
                "tick {tick}: x {world_x} outside the arena"
            );
            assert!(
                y >= -HALF && y <= HALF,
                "tick {tick}: y {y} outside the arena"
            );
        }
        assert!(
            m.view_w >= m.stage.bound_right - m.stage.bound_left,
            "the aimed camera shows the whole arena: {} wide",
            m.view_w
        );
    }
}

#[test]
fn the_direction_picks_the_side_and_the_height() {
    let at = (0.0, -256.0);
    let (right, left) = (teleport(at, k::R, 40), teleport(at, k::L, 40));
    assert!(
        right.dx > 100.0 && (right.dx + left.dx).abs() < 1.0,
        "{} and {}",
        right.dx,
        left.dx
    );
    let (up, down) = (teleport(at, k::U, 40), teleport(at, k::D, 40));
    assert!(up.dy < -100.0 && up.dx.abs() < 1.0);
    assert!(down.dy > 100.0 && down.dx.abs() < 1.0);
    let diagonal = teleport(at, k::U | k::R, 40);
    assert!(diagonal.dx > 100.0 && diagonal.dy < -100.0);
}

#[test]
fn a_long_push_crosses_the_arena_but_never_leaves_it() {
    let across = teleport((-HALF + 100.0, 0.0), k::R, 190);
    assert!(across.x > HALF - 100.0 && across.x < HALF, "{}", across.x);
    let back = teleport((-HALF + 100.0, 0.0), k::L, 120);
    assert!(back.x > -HALF, "{}", back.x);
    let down = teleport((0.0, 0.0), k::D, 90);
    assert_eq!(down.dy, 0.0, "the floor stops him");
}
