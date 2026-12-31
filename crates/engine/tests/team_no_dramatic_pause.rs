use crate::support;
use support::*;
use ume_engine::matchs::{Event, Match};

const CNS: &str = "
[Statedef 240]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 240, pause]
type = Pause
trigger1 = Time = 0
time = 20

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
poweradd = 500
anim = -1

[Statedef 260]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 260, slow]
type = SlowMo
trigger1 = Time = 0
time = 40

[Statedef 270]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 270, zoom]
type = Zoom
trigger1 = Time = 0
scale = 1.6
time = 30
";

fn one_v_one() -> Match {
    let mut m = duel(mugen_char("a", CNS), mugen_char("b", CNS));
    face_off(&mut m, 200.0);
    m
}

fn two_v_two() -> Match {
    let mut m = one_v_one();
    m.team_size = [2, 2];
    m
}

fn activate(m: &mut Match, state: i32) {
    enter(m, 0, state);
    m.events.clear();
    m.tick(&[0, 0]);
}

#[test]
fn a_team_fight_counts_as_crowded_and_a_duel_does_not() {
    assert!(!one_v_one().crowded(), "1v1 keeps the cinematic pause");
    assert!(two_v_two().crowded(), "anything bigger than 1v1 drops it");
}

#[test]
fn superpause_and_pause_still_freeze_a_one_v_one() {
    for state in [240, 250] {
        let mut m = one_v_one();
        activate(&mut m, state);
        assert!(
            m.pause.is_some(),
            "state {state}: a duel keeps its dramatic pause"
        );
    }
}

#[test]
fn superpause_in_a_team_fight_keeps_everyone_moving_but_still_spends_the_super() {
    let mut m = two_v_two();
    let power = m.fighters[0].power;
    activate(&mut m, 250);
    assert!(
        m.pause.is_none(),
        "no world freeze when more than two fighters are on the card"
    );
    assert_eq!(
        m.fighters[0].unhittable, 0,
        "no free invulnerability without the pause"
    );
    assert_eq!(
        m.fighters[0].power,
        power + 500.0,
        "the ability itself still resolves"
    );
    assert!(
        m.events.iter().any(|e| matches!(e, Event::Super { .. })),
        "HUD and effects still hear about the super"
    );
    let t = m.fighters[1].state_time;
    ticks(&mut m, 5);
    assert_eq!(m.fighters[1].state_time, t + 5, "the rival keeps acting");
}

#[test]
fn plain_pause_slowmo_and_zoom_are_skipped_in_a_team_fight() {
    let mut m = two_v_two();
    activate(&mut m, 240);
    assert!(m.pause.is_none(), "Pause does not freeze a team fight");
    let mut m = two_v_two();
    activate(&mut m, 260);
    assert_eq!(m.slow_mo, 0, "SlowMo does not slow a team fight");
    let mut m = two_v_two();
    activate(&mut m, 270);
    assert!(
        m.zoom_request.is_none(),
        "Zoom does not pull the camera off the players"
    );
}

#[test]
fn slowmo_and_zoom_still_work_in_a_one_v_one() {
    let mut m = one_v_one();
    activate(&mut m, 260);
    assert!(m.slow_mo > 0);
    let mut m = one_v_one();
    activate(&mut m, 270);
    assert!(m.zoom_request.is_some());
}
