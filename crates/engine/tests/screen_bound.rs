use crate::support;
use support::*;
use ume_engine::matchs::Match;

const CNS: &str = "
[Statedef 700]
type = A
movetype = I
physics = N
anim = 0
ctrl = 0
velset = 20, 0

[State 700, leave]
type = ScreenBound
trigger1 = Time < 40
value = 0
movecamera = 0, 0
";

fn right_edge(m: &Match) -> f32 {
    m.camera.x + m.view_w / 2.0
}

fn flying() -> Match {
    let mut m = duel(mugen_char("a", CNS), mugen_char("b", ""));
    face_off(&mut m, 100.0);
    enter(&mut m, 0, 700);
    m.fighters[0].pos.y = -200.0;
    ticks(&mut m, 30);
    m
}

#[test]
fn an_unbound_fighter_leaves_the_screen_and_returns_when_the_controller_stops() {
    let mut m = flying();
    assert!(
        m.fighters[0].pos.x > right_edge(&m) + 100.0,
        "x {}",
        m.fighters[0].pos.x
    );
    ticks(&mut m, 15);
    assert!(
        m.fighters[0].pos.x <= right_edge(&m),
        "x {}",
        m.fighters[0].pos.x
    );
}

#[test]
fn hit_pause_keeps_the_last_bound_choice() {
    let mut m = flying();
    let x = m.fighters[0].pos.x;
    m.fighters[0].hit_pause = 5;
    ticks(&mut m, 4);
    assert_eq!(m.fighters[0].pos.x, x);
    assert_eq!(m.fighters[0].move_camera, [false, false]);
}
