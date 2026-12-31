use super::*;

const START: &str = "[Command]\nname = \"s\"\ncommand = s\ntime = 1\n";

#[test]
fn a_charge_the_author_locked_is_found() {
    let cmd = format!("{START}[Statedef -1]\n[State -1, Power Charge]\ntype = ChangeState\nTriggerall = power < 0\nvalue = 500\ntriggerall = command = \"s\"\ntrigger1 = ctrl\n");
    assert_eq!(
        start_button(&cmd),
        StartButton {
            names: vec!["s".into()],
            locked: Some(500),
            ..Default::default()
        }
    );
}

#[test]
fn a_locked_taunt_is_not_taken_for_the_charge() {
    let taunt = "[Statedef -1]\n[State -1, Taunt]\ntype = ChangeState\nvalue = 195\ntriggerall = command = \"s\"\ntriggerall = power < 0\ntrigger1 = ctrl\n";
    assert_eq!(
        start_button(&format!("{START}{taunt}")),
        StartButton {
            names: vec!["s".into()],
            ..Default::default()
        }
    );
}

#[test]
fn a_button_that_also_opens_combinations_keeps_control_while_charging() {
    assert!(start_button("[Command]\nname = \"assist\"\ncommand = /s+x\n").shared);
    assert!(start_button("[Command]\nname = \"assist\"\ncommand = ~D, s\n").shared);
    assert!(
        !start_button(&format!(
            "{START}[Command]\nname = \"hold_s\"\ncommand = /s\n"
        ))
        .shared
    );
}
