use super::*;

const START: &str = "[Command]\nname = \"s\"\ncommand = s\ntime = 1\n";

#[test]
fn a_charge_the_author_locked_is_found() {
    let cmd = format!("{START}[Statedef -1]\n[State -1, Power Charge]\ntype = ChangeState\nTriggerall = power < 0\nvalue = 500\ntriggerall = command = \"s\"\ntrigger1 = ctrl\n");
    assert_eq!(start_button(&cmd), StartButton { locked: Some(500), ..Default::default() });
}

#[test]
fn a_taunt_on_the_button_is_remembered_even_when_it_is_locked() {
    let taunt = "[Statedef -1]\n[State -1, Taunt]\ntype = ChangeState\nvalue = 195\ntriggerall = command = \"s\"\ntrigger1 = ctrl\n";
    assert_eq!(start_button(&format!("{START}{taunt}")), StartButton { taunts: true, ..Default::default() });
    let locked = format!("{START}{taunt}triggerall = power < 0\n");
    assert_eq!(start_button(&locked), StartButton { taunts: true, ..Default::default() });
}

#[test]
fn a_button_that_also_opens_combinations_keeps_control_while_charging() {
    assert!(start_button("[Command]\nname = \"assist\"\ncommand = /s+x\n").shared);
    assert!(start_button("[Command]\nname = \"assist\"\ncommand = ~D, s\n").shared);
    assert!(!start_button(&format!("{START}[Command]\nname = \"hold_s\"\ncommand = /s\n")).shared);
}
