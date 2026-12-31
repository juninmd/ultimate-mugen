use crate::support::*;
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;
use ume_engine::commands::parse_command;
use ume_engine::input::InputSource;

const HOVER: i32 = 10000;
const CNS: &str = "
[Statedef 0]
type = S
physics = S
ctrl = 1

[Statedef 10000]
type = U
movetype = I
physics = N
ctrl = 0

[State 10000, land]
type = ChangeState
trigger1 = command = \"drop\"
value = 0

[Statedef 10001]
type = S
movetype = I
physics = N
ctrl = 0

[State 10001, end]
type = ChangeState
trigger1 = Time = 70
value = 0
";

fn flyer(button: &str) -> Arc<CharDef> {
    let mut def = Arc::try_unwrap(mugen_char("flyer", CNS)).ok().unwrap();
    def.commands.push(parse_command("drop", button, 1, 1));
    Arc::new(def)
}

fn ticks_until_free(button: &str) -> Option<usize> {
    let mut m = duel(flyer(button), flyer(button));
    ticks(&mut m, 30);
    face_off(&mut m, 200.0);
    enter(&mut m, 0, HOVER);
    let mut ai = Ai::new(6, 7);
    (0..400).find(|_| {
        let bits = ai.poll(&m, 0);
        m.tick(&[bits, 0]);
        m.fighters[0].state_no != HOVER
    })
}

#[test]
fn the_cpu_leaves_a_stance_that_waits_for_a_button() {
    for button in ["a", "b", "c", "x", "y", "z"] {
        let ticks = ticks_until_free(button);
        assert!(
            ticks.is_some_and(|ticks| ticks > 60 && ticks < 200),
            "waiting for {button}: {ticks:?}"
        );
    }
}

#[test]
fn a_move_that_ends_by_itself_is_not_disturbed() {
    let mut m = duel(flyer("a"), flyer("a"));
    ticks(&mut m, 30);
    face_off(&mut m, 200.0);
    enter(&mut m, 0, 10001);
    let mut ai = Ai::new(6, 7);
    while m.fighters[0].state_no == 10001 {
        let bits = ai.poll(&m, 0);
        assert_eq!(bits & !15, 0);
        m.tick(&[bits, 0]);
    }
}
