use crate::chardef::{MoveInfo, StateDef};
use crate::commands::CommandDef;
use crate::move_ai::{command_referenced, looks_ai_name};
use std::collections::HashMap;

fn is_hold_or_recovery(name: &str) -> bool {
    let b = name.as_bytes();
    (b.len() >= 4 && b[..4].eq_ignore_ascii_case(b"hold"))
        || (b.len() >= 8 && b[..8].eq_ignore_ascii_case(b"recovery"))
}

pub(super) fn movelist(commands: &[CommandDef], states: &HashMap<i32, StateDef>) -> Vec<MoveInfo> {
    let mut movelist: Vec<MoveInfo> = Vec::with_capacity(commands.len().min(64));
    for c in commands.iter().filter(|c| !c.raw.is_empty()) {
        if !c.raw.contains(',') && !c.raw.contains('+') {
            continue;
        }
        if is_hold_or_recovery(&c.name) || movelist.iter().any(|m| m.command == c.name) {
            continue;
        }
        if !command_referenced(states, &c.name) && !looks_ai_name(&c.name) {
            continue;
        }
        movelist.push(MoveInfo {
            name: c.name.replace('_', " "),
            input: c.raw.clone(),
            command: c.name.clone(),
            cost: crate::move_cost::cost_of(states, &c.name),
            drain: false,
            forms: u32::MAX,
            state: -1,
            description: String::new(),
        });
    }
    movelist
}

pub(super) fn ai_commands(commands: &[CommandDef]) -> Vec<String> {
    commands
        .iter()
        .filter(|c| {
            let is_dir = ["fwd", "back", "up", "down", "ff", "bb"]
                .iter()
                .any(|d| d.eq_ignore_ascii_case(&c.name));
            !is_hold_or_recovery(&c.name) && !is_dir
        })
        .map(|c| c.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::parse_command;

    #[test]
    fn dead_aliases_are_dropped_but_ai_named_commands_stay_for_the_ai_section() {
        let commands = vec![
            parse_command("JAB", "~D, DF, F, x", 1, 1),
            parse_command("fwd_x", "/$F,x", 1, 1),
            parse_command("AI Prueba", "y+z", 1, 1),
        ];
        let mut states = HashMap::new();
        crate::cns::parse_states("[Statedef -1]\n[State -1, jab]\ntype = ChangeState\ntrigger1 = command = \"JAB\"\nvalue = 200\n", &mut states, true);
        let list = movelist(&commands, &states);
        let names: Vec<_> = list.iter().map(|m| m.command.as_str()).collect();
        assert!(names.contains(&"JAB"));
        assert!(names.contains(&"AI Prueba"));
        assert!(!names.iter().any(|n| n.starts_with("fwd")));
    }
}
