use crate::support;
use support::*;

fn background_ticks_during(controller: &str) -> i64 {
    let cns = format!("[Statedef 700]\ntype = S\nmovetype = I\nphysics = N\nanim = 0\nctrl = 0\n[State 700, stop]\ntype = {controller}\ntrigger1 = Time = 0\ntime = 30\n");
    let mut m = duel(mugen_char("a", &cns), mugen_char("b", ""));
    enter(&mut m, 0, 700);
    ticks(&mut m, 2);
    assert!(m.pause.is_some(), "{controller} did not pause");
    let before = m.bg_time;
    ticks(&mut m, 10);
    m.bg_time - before
}

#[test]
fn the_background_freezes_by_default() {
    assert_eq!(background_ticks_during("Pause"), 0);
    assert_eq!(background_ticks_during("SuperPause"), 0);
}

#[test]
fn pausebg_zero_keeps_the_background_moving_in_both_pauses() {
    assert_eq!(background_ticks_during("Pause\npausebg = 0"), 10);
    assert_eq!(background_ticks_during("SuperPause\npausebg = 0"), 10);
}
