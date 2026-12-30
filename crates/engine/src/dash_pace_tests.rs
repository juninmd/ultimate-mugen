use crate::chardef::CharDef;
use crate::common::{common_def, flat_stage};
use crate::matchs::Match;
use std::sync::Arc;

fn fighter(states: &str) -> CharDef {
    let mut def = CharDef::empty("runner");
    crate::cns::parse_states(states, &mut def.states, true);
    def
}

fn fight(def: CharDef, state: i32, gap: f32) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    let def = Arc::new(def);
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(Arc::new(CharDef::empty("rival")), 1, 0, 1);
    m.round_state = 2;
    (m.fighters[0].pos.x, m.fighters[1].pos.x) = (0.0, gap);
    m.change_state(0, state, def);
    m
}

fn first_step(states: &str, state: i32) -> f32 {
    let mut m = fight(fighter(states), state, 300.0);
    m.tick(&[0, 0]);
    m.fighters[0].pos.x
}

const OWN_ROUTES: &str = r#"
[Statedef 60]
type = S
physics = N
velset = 8, 0
[State 60, on]
type = ChangeState
trigger1 = Time > 40
value = 61
[Statedef 61]
type = S
physics = N
velset = 8, 0
[Statedef 65]
type = A
physics = N
velset = 8, 0
[Statedef 100]
type = S
physics = N
velset = 8, 0
[Statedef 230]
type = S
movetype = A
physics = N
velset = 8, 0
[State 230, hit]
type = HitDef
trigger1 = Time = 0
[Statedef -1]
[State -1, dash]
type = ChangeState
value = ifelse(pos y >= 0, 60, 65)
trigger1 = command = "FF"
[State -1, dash punch]
type = ChangeState
value = 230
trigger1 = command = "FF" && command = "x"
"#;

#[test]
fn a_dash_covers_twice_the_ground_of_its_script_speed() {
    for state in [60, 61, 65] {
        assert_eq!(first_step(OWN_ROUTES, state), 16.0, "state {state}");
    }
}

#[test]
fn moves_that_are_not_the_dash_keep_their_speed() {
    for state in [100, 230] {
        assert_eq!(first_step(OWN_ROUTES, state), 8.0, "state {state}");
    }
}

#[test]
fn a_fighter_without_routes_dashes_on_the_usual_states() {
    let def = CharDef::empty("plain");
    assert_eq!(def.dash_states().list(), [100, 105, 110, 115]);
    let turned = fighter("[Statedef 110]\ntype = S\n[Statedef 100]\ntype = S\nmovetype = A\n");
    assert_eq!(turned.dash_states().list(), [100, 105, 115]);
}

#[test]
fn the_extra_speed_never_carries_the_runner_through_the_rival() {
    let fast = "[Statedef 100]\ntype = S\nphysics = N\nvelset = 30, 0\n";
    let mut m = fight(fighter(fast), 100, 40.0);
    for _ in 0..4 {
        m.tick(&[0, 0]);
        assert!(m.fighters[0].pos.x < m.fighters[1].pos.x);
    }
}
