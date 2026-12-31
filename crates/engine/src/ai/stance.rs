use crate::input::k;
use crate::matchs::Match;

const FIRST_MOVE: i32 = 200;
const PATIENCE: i32 = 75;
const PRESS_EVERY: i32 = 12;
const WAYS_OUT: [u32; 7] = [k::A, k::X, k::B, k::Y, k::C, k::Z, k::D];

pub(super) fn way_out(m: &Match, me: usize) -> Option<u32> {
    let f = &m.fighters[me];
    let waits_for_a_button = f.alive
        && !f.ctrl
        && f.move_type == 'I'
        && f.state_time > PATIENCE
        && f.state_no >= FIRST_MOVE
        && f.state_no != f.def.charge_state
        && f.state_giver.is_none()
        && f.bind.is_none()
        && m.pause.is_none();
    if !waits_for_a_button {
        return None;
    }
    let turn = (f.state_time - PATIENCE - 1) / PRESS_EVERY;
    let pressed = (f.state_time - PATIENCE - 1) % PRESS_EVERY < 2;
    Some(if pressed {
        WAYS_OUT[turn as usize % WAYS_OUT.len()]
    } else {
        0
    })
}
