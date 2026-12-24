use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;

const CAPTOR: &str = "
[Statedef 0]
type = S
physics = S
ctrl = 1

[Statedef 900]
type = S
movetype = A
physics = N
ctrl = 0

[Statedef 5131]
type = L
movetype = H
physics = N
velset = 0,0

[State 5131, anim]
type = ChangeAnim
trigger1 = Time = 0
value = 5100

[State 5131, pos]
type = PosSet
trigger1 = Time = 0
y = -25

[State 5131, freeze]
type = PosFreeze
trigger1 = 1

[State 5131, bounce]
type = ChangeState
trigger1 = AnimTime = 0
value = 5132

[Statedef 5132]
type = A
movetype = H
physics = N
velset = 0,-4

[State 5132, gravity]
type = VelAdd
trigger1 = 1
y = .4

[State 5132, land]
type = SelfState
trigger1 = Vel Y > 0 && Pos Y >= 0
value = 5110

[Statedef 805]
type = A
movetype = H
physics = N
velset = 0,0

[Statedef 820]
type = A
movetype = H
physics = N
velset = 0,-6

[State 820, land]
type = SelfState
trigger1 = Vel Y > 0 && Pos Y >= 0
value = 5100

[Statedef 840]
type = A
movetype = H
physics = N
velset = 0,0

[State 840, recover]
type = SelfState
trigger1 = Time = 5
value = 5035

[Statedef 860]
type = A
movetype = H
physics = N
velset = 0,0

[State 860, release]
type = SelfState
trigger1 = Time = 350
value = 5050
";

fn captured(victim: Arc<CharDef>, state: i32, height: f32) -> Match {
    let captor = mugen_char("captor", CAPTOR);
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(captor.clone(), 0, 0, 1);
    m.add_player(victim, 1, 0, 2);
    m.start_round();
    while m.round_state != 2 || !m.fighters[1].ctrl {
        m.tick(&[0, 0]);
    }
    let giver = m.fighters[0].id;
    m.fighters[1].pos.y = -height;
    m.fighters[1].ctrl = false;
    m.change_state(1, state, captor);
    m.fighters[1].state_giver = Some(giver);
    m
}

fn ticks_until_back_on_its_feet(m: &mut Match, limit: i32) -> i32 {
    for t in 0..limit {
        m.tick(&[0, 0]);
        let f = &m.fighters[1];
        if f.ctrl && f.pos.y >= f.ground_level - 0.01 {
            return t;
        }
    }
    let f = &m.fighters[1];
    panic!(
        "still stuck after {limit} ticks: state {} y {} vel {}",
        f.state_no, f.pos.y, f.vel.y
    );
}

fn kaito() -> Arc<CharDef> {
    fighters::compiled("kaito")
}

#[test]
fn a_native_victim_leaves_a_script_bounce_that_waits_for_the_end_of_its_animation() {
    let mut m = captured(kaito(), 5131, 0.0);
    for _ in 0..12 {
        m.tick(&[0, 0]);
    }
    assert_ne!(
        m.fighters[1].state_no, 5131,
        "the bounce lasts as long as its animation, not until the watchdog"
    );
    ticks_until_back_on_its_feet(&mut m, 200);
    assert_eq!(m.fighters[1].ikemen.rescued, 0);
}

#[test]
fn a_victim_left_hanging_by_an_idle_captor_falls_soon() {
    let mut m = captured(kaito(), 805, 160.0);
    ticks_until_back_on_its_feet(&mut m, 260);
    assert_eq!(m.fighters[1].ikemen.rescued, 0);
}

#[test]
fn a_victim_drifting_up_without_gravity_comes_back() {
    let mut m = captured(kaito(), 820, 40.0);
    ticks_until_back_on_its_feet(&mut m, 360);
    assert_eq!(m.fighters[1].ikemen.rescued, 0);
}

#[test]
fn a_victim_sent_to_a_state_it_does_not_have_recovers_with_a_standard_one() {
    let mut m = captured(kaito(), 840, 60.0);
    ticks_until_back_on_its_feet(&mut m, 200);
    assert_eq!(m.fighters[1].ikemen.rescued, 0);
}

#[test]
fn a_victim_stays_captive_while_the_captor_is_still_attacking() {
    let mut m = captured(kaito(), 805, 160.0);
    let captor = m.fighters[0].def.clone();
    m.change_state(0, 900, captor);
    for _ in 0..200 {
        m.tick(&[0, 0]);
    }
    let f = &m.fighters[1];
    assert_eq!(
        (f.state_no, f.pos.y),
        (805, -160.0),
        "a long throw keeps its victim until the script lets go"
    );
}

#[test]
fn a_victim_held_still_waits_for_the_second_move_of_a_long_super() {
    let mut m = captured(kaito(), 860, 57.0);
    for t in 0..300 {
        if t == 0 || t == 60 {
            let captor = m.fighters[0].def.clone();
            m.change_state(0, 900, captor);
        }
        m.tick(&[0, 0]);
    }
    let f = &m.fighters[1];
    assert_eq!(
        (f.state_no, f.pos.y),
        (860, -57.0),
        "a captor that chains into another attack still owns the victim"
    );
}
