use crate::support;
use support::*;

const CNS: &str = "
[Statedef 700]
type = A
movetype = H
physics = N
anim = 0

[Statedef 5010]
type = A
movetype = H
physics = N
anim = 0

[Statedef 710]
type = S
movetype = A
physics = S
anim = 0
ctrl = 0

[State 710, dive]
type = VelSet
trigger1 = Time = 0
y = 10

[State 710, landed]
type = ChangeState
trigger1 = Vel Y > 0 && Pos Y >= 0
value = 720

[Statedef 720]
type = S
movetype = I
physics = S
anim = 0
ctrl = 0
";

fn height_after(state: i32) -> f32 {
    let mut m = duel(mugen_char("a", CNS), mugen_char("b", ""));
    enter(&mut m, 0, state);
    m.fighters[0].pos.y = -100.0;
    m.fighters[0].vel = Default::default();
    ticks(&mut m, 20);
    m.fighters[0].pos.y
}

#[test]
fn a_victim_state_without_physics_holds_its_height() {
    assert_eq!(height_after(700), -100.0);
}

#[test]
fn a_regular_get_hit_state_without_physics_still_falls() {
    assert!(height_after(5010) > -100.0);
}

#[test]
fn a_ground_state_that_lands_by_script_sees_its_own_landing() {
    let mut m = duel(mugen_char("a", CNS), mugen_char("b", ""));
    enter(&mut m, 0, 710);
    m.fighters[0].pos.y = -45.0;
    ticks(&mut m, 8);
    assert_eq!((m.fighters[0].state_no, m.fighters[0].pos.y), (720, 0.0));
}
