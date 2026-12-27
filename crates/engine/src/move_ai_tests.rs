use super::*;
use crate::chardef::CharDef;

fn def_with(text: &str) -> CharDef {
    let mut def = CharDef::empty("test");
    crate::cns::parse_states(text, &mut def.states, true);
    def
}

fn mv(command: &str) -> MoveInfo {
    MoveInfo {
        name: command.into(),
        input: "x".into(),
        command: command.into(),
        cost: 0.0,
        drain: false,
        forms: u32::MAX,
        state: -1,
        description: String::new(),
    }
}

#[test]
fn ai_level_and_var59_only_moves_are_hidden_from_the_playable_list() {
    let def = def_with(
        "[Statedef -1]\n[State -1, human]\ntype = ChangeState\ntriggerall = ailevel = 0\ntrigger1 = command = \"SPECIAL\"\nvalue = 1000\n\n[State -1, cpu]\ntype = ChangeState\ntriggerall = ailevel > 0\ntrigger1 = command = \"CPU_ONLY\"\nvalue = 1100\n\n[State -1, var59]\ntype = ChangeState\ntriggerall = var(59) != 0\ntrigger1 = command = \"AI_FLAG\"\nvalue = 1200\n",
    );
    assert!(!is_ai_only(&def, &mv("SPECIAL")));
    assert!(is_ai_only(&def, &mv("CPU_ONLY")));
    assert!(is_ai_only(&def, &mv("AI_FLAG")));
}

#[test]
fn a_command_with_both_human_and_ai_routes_stays_playable() {
    let def = def_with(
        "[Statedef -1]\n[State -1, human]\ntype = ChangeState\ntrigger1 = command = \"SHARED\"\ntrigger2 = ailevel = 0\nvalue = 200\n\n[State -1, cpu]\ntype = ChangeState\ntrigger1 = command = \"SHARED\"\ntrigger2 = ailevel > 0\nvalue = 300\n",
    );
    assert!(!is_ai_only(&def, &mv("SHARED")));
}

#[test]
fn ai_named_commands_without_a_human_state_are_ai_exclusive() {
    let def = def_with("[Statedef -1]\n");
    assert!(is_ai_only(&def, &mv("AI Prueba")));
    assert!(is_ai_only(&def, &mv("CPU1")));
    assert!(!is_ai_only(&def, &mv("Aimed Kick")));
    assert!(!looks_ai_name("Aimed Kick"));
}

#[test]
fn referenced_command_detection_ignores_positive_states() {
    let def = def_with("[Statedef -1]\n[State -1, a]\ntype = ChangeState\ntrigger1 = command = \"SPECIAL\"\nvalue = 100\n");
    assert!(command_referenced(&def.states, "SPECIAL"));
    assert!(!command_referenced(&def.states, "OTHER"));
}
