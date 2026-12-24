use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::commands::parse_command;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;

const HALF: f32 = 554.0 * 5.0;
const TELEPORT: &str = include_str!("../../../tools/mugen2umf/overlays/goku_ssj4_ki_teleport.cns");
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

fn teleport(at: (f32, f32), aim: u32, hold: usize) -> Jump {
    let mut m = arena(at.0, at.1);
    m.tick(&[k::X | k::Y, 0]);
    for _ in 1..hold {
        m.tick(&[k::X | k::Y | aim, 0]);
    }
    assert_eq!(
        m.fighters[0].state_no, 1350,
        "he keeps concentrating while both buttons are held"
    );
    for _ in 0..30 {
        m.tick(&[0, 0]);
        let f = &m.fighters[0];
        if f.state_no == 1351 && f.state_time == 7 {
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
fn a_longer_hold_goes_farther_even_with_an_empty_meter() {
    let reach: Vec<f32> = [5, 30, 60, 120]
        .iter()
        .map(|&t| teleport((0.0, 0.0), k::R, t).dx)
        .collect();
    assert!(reach[0] > 40.0 && reach[0] < 100.0, "a tap is a short step");
    for w in reach.windows(2) {
        assert!(w[1] > w[0] * 1.5, "{} then {}", w[0], w[1]);
    }
}

#[test]
fn the_direction_picks_the_landing_spot_even_when_everything_is_let_go_at_once() {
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
fn a_full_charge_crosses_the_arena_but_never_leaves_it() {
    let across = teleport((-HALF + 100.0, 0.0), k::R, 230);
    assert!(across.x > HALF - 100.0 && across.x < HALF, "{}", across.x);
    let back = teleport((-HALF + 100.0, 0.0), k::L, 120);
    assert!(back.x > -HALF, "{}", back.x);
    let down = teleport((0.0, 0.0), k::D, 90);
    assert_eq!(down.dy, 0.0, "the floor stops him");
}
