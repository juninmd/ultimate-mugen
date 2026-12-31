use super::super::air_variant::{reset_rule, USED_VAR};
use super::spec::{MugenFile, MugenSpec};
use std::collections::{HashMap, HashSet};
use ume_engine::chardef::StateDef;
use ume_engine::cns::parse_states;

const VARS: i32 = 60;

fn number(text: &str) -> Option<i32> {
    let text = text.trim_start();
    let digits = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    text[..digits].parse().ok()
}

fn collect(text: &str, used: &mut HashSet<i32>) {
    for line in text.lines() {
        let line = line
            .split(';')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        for (at, _) in line.match_indices("var(") {
            if !line[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                used.extend(number(&line[at + 4..]));
            }
        }
        if let Some(("v", value)) = line.split_once('=').map(|(key, value)| (key.trim(), value)) {
            used.extend(number(value));
        }
    }
}

fn files(spec: &MugenSpec) -> impl Iterator<Item = &MugenFile> {
    spec.st
        .iter()
        .chain(&spec.stcommon)
        .chain([&spec.cns, &spec.cmd])
}

pub(super) fn free(spec: &MugenSpec) -> i32 {
    let mut used = HashSet::new();
    files(spec).for_each(|file| collect(&file.text, &mut used));
    if used.contains(&USED_VAR) {
        (0..VARS)
            .rev()
            .find(|var| !used.contains(var))
            .unwrap_or(USED_VAR)
    } else {
        USED_VAR
    }
}

pub(super) fn renamed(cns: &str, var: i32) -> String {
    if var == USED_VAR {
        return cns.to_string();
    }
    cns.replace(&format!("var({USED_VAR})"), &format!("var({var})"))
        .replace(&format!("v = {USED_VAR}\n"), &format!("v = {var}\n"))
}

pub(super) fn reset_on_ground(states: &mut HashMap<i32, StateDef>, var: i32) {
    parse_states(
        &format!("[Statedef -2]\n\n{}", renamed(&reset_rule(), var)),
        states,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter(cns: &str) -> MugenSpec {
        MugenSpec {
            cns: MugenFile {
                name: "a.cns".into(),
                text: cns.into(),
            },
            ..Default::default()
        }
    }

    #[test]
    fn an_author_who_uses_the_same_variable_keeps_it() {
        assert_eq!(
            free(&fighter(
                "trigger1 = fvar(57) = 1\ntrigger1 = sysvar(57)\n;var(57)"
            )),
            USED_VAR
        );
        assert_eq!(free(&fighter("trigger1 = Var( 57 ) = 1\nv = 59")), 58);
        assert_eq!(free(&fighter("value = var(57)+var(59)\nvar(58) = 1")), 56);
    }

    #[test]
    fn the_air_special_comes_back_after_landing() {
        let mut states = HashMap::new();
        parse_states(
            "[Statedef -2]\n\n[State -2, author]\ntype = Null\ntrigger1 = 1\n",
            &mut states,
            true,
        );
        reset_on_ground(&mut states, 58);
        assert_eq!(states[&-2].controllers.len(), 2);
        assert!(
            renamed(&reset_rule(), 58).contains("var(58)")
                && !renamed(&reset_rule(), 58).contains("57")
        );
    }
}
