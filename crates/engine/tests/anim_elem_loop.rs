use crate::support;
use std::sync::Arc;
use support::*;

const CNS: &str = "
[Statedef 700]
type = S
movetype = I
physics = N
anim = 700
ctrl = 0

[State 700, first]
type = VarAdd
trigger1 = AnimElem = 1
var(1) = 1

[State 700, second]
type = VarAdd
trigger1 = AnimElem = 2
var(2) = 1

[State 700, third]
type = VarAdd
trigger1 = AnimElem = 3
var(3) = 1
";

fn hits_per_element(times: [i32; 3], loop_start: usize, ran: usize) -> [i32; 3] {
    let mut def = mugen_char("a", CNS);
    let mut a = anim(700, times.map(|t| frame(t, vec![], vec![HURT])).to_vec());
    a.loop_start = loop_start;
    Arc::get_mut(&mut def)
        .expect("unshared")
        .anims
        .insert(700, a);
    let mut m = duel(def, mugen_char("b", ""));
    face_off(&mut m, 200.0);
    enter(&mut m, 0, 700);
    ticks(&mut m, ran);
    let v = &m.fighters[0].vars;
    [v[1], v[2], v[3]]
}

#[test]
fn the_element_a_loop_returns_to_does_not_trigger_again() {
    assert_eq!(hits_per_element([2, 2, 5], 2, 40), [1, 1, 1]);
    assert_eq!(hits_per_element([2, 2, 5], 1, 12), [1, 1, 2]);
    assert_eq!(hits_per_element([2, 2, 5], 0, 22), [1, 3, 2]);
}

#[test]
fn an_endless_element_triggers_only_when_it_starts() {
    assert_eq!(hits_per_element([2, 2, -1], 0, 40), [1, 1, 1]);
}
