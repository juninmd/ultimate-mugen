use crate::support;
use support::*;

const CNS: &str = "
[Statedef 700]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0


[Statedef 710]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 710, slam]
type = TargetState
trigger1 = Time = 3
value = 730

[Statedef 720]
type = A
movetype = H
physics = N

[Statedef 730]
type = A
movetype = H
physics = N

[State 730, pose]
type = ChangeAnim2
trigger1 = Time = 0
value = 1000

[State 730, count]
type = VarAdd
trigger1 = Time = 0
var(5) = 1
";

fn victim_after_throw(thrower: usize) -> (i32, i32, i32) {
    let mut m = duel(mugen_char("a", CNS), mugen_char("b", CNS));
    face_off(&mut m, 30.0);
    let victim = 1 - thrower;
    let (def, victim_id) = (m.fighters[thrower].def.clone(), m.fighters[victim].id);
    m.fighters[thrower].targets.push((victim_id, 0));
    m.change_state(victim, 720, def.clone());
    m.change_state(thrower, 710, def);
    ticks(&mut m, 8);
    let f = &m.fighters[victim];
    (f.state_no, f.anim_no, f.vars[5])
}

#[test]
fn a_thrown_fighter_runs_the_first_tick_of_the_state_on_both_sides() {
    assert_eq!(victim_after_throw(0), (730, 1000, 1));
    assert_eq!(victim_after_throw(1), (730, 1000, 1));
}
