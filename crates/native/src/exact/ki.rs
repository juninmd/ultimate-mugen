use super::super::ability_spec::ChargeSpec;
use super::super::charge::{charge_code, CHARGE_COMMAND, CHARGE_STATE};
use super::super::charge_ramp::{GAIN_GROWTH_PER_TICK, MAX_GAIN, START_GAIN};
use super::super::types::NativeChar;
use super::overlay::overlay_block;
use super::spec::MugenSpec;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use ume_engine::chardef::{CharDef, MoveInfo};
use ume_engine::cns::parse_states;
use ume_engine::commands::parse_command;
use ume_formats::ini::{parse_ini_no_lines, Section};

const TAUNTS: RangeInclusive<i32> = 190..=199;
const TAUNT_HOLD_TICKS: i32 = 14;
const POSES: [i32; 3] = [196, 195, 0];

#[derive(Debug, Default, PartialEq)]
struct StartButton {
    locked: Option<i32>,
    taunts: bool,
    shared: bool,
}

fn entry<'a>(section: &'a Section, key: &str) -> Option<&'a str> {
    section.entries.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace() && *c != '"').collect::<String>().to_ascii_lowercase()
}

fn symbols(command: &str) -> Vec<&str> {
    command.split([',', '+']).map(|part| part.trim().trim_start_matches(|c: char| "/~$>".contains(c) || c.is_ascii_digit())).collect()
}

fn start_button(cmd: &str) -> StartButton {
    let sections = parse_ini_no_lines(cmd);
    let mut found = StartButton::default();
    let mut names = vec![];
    for section in sections.iter().filter(|section| section.lname.trim() == "command") {
        let symbols = symbols(entry(section, "command").unwrap_or_default());
        match symbols.as_slice() {
            ["s"] => names.extend(entry(section, "name").map(|name| format!("command={}", compact(name)))),
            many => found.shared |= many.contains(&"s"),
        }
    }
    for section in &sections {
        let triggers: Vec<String> = section.entries.iter().filter(|(key, _)| key.starts_with("trigger")).map(|(_, value)| compact(value)).collect();
        let starts = triggers.iter().any(|trigger| names.iter().any(|name| trigger.contains(name.as_str())));
        let Some(state) = entry(section, "value").filter(|_| starts).and_then(|value| value.parse().ok()) else { continue };
        if TAUNTS.contains(&state) {
            found.taunts = true;
        } else if triggers.iter().any(|trigger| trigger.contains("power<0")) {
            found.locked = Some(state);
        }
    }
    found
}

fn unlock(state: i32, input: &str, d: &mut CharDef) {
    d.commands.push(parse_command(CHARGE_COMMAND, input, 1, 1));
    d.movelist.push(MoveInfo { name: "Charge Energy".into(), input: if input == "/s" { "hold Start" } else { input }.into(), command: CHARGE_COMMAND.into(), cost: 0.0, drain: false, forms: u32::MAX, state, description: String::new() });
    let ramp = MAX_GAIN - START_GAIN;
    let cns = format!(
        "[Statedef -1]\n\n[State -1, charge]\ntype = ChangeState\nvalue = {state}\ntriggerall = !IsHelper && command = \"{CHARGE_COMMAND}\"\ntriggerall = power < powermax\ntrigger1 = ctrl\n\n\
         [Statedef -2]\n\n[State -2, charge faster the longer it is held]\ntype = PowerAdd\ntrigger1 = !IsHelper && StateNo = {state} && Time >= 7\nvalue = min({ramp:?}, Time * {GAIN_GROWTH_PER_TICK:?})\n"
    );
    parse_states(&cns, &mut d.states, true);
    d.charge_state = state;
}

fn install(spec: Option<&ChargeSpec>, anim_no: &HashMap<String, i32>, start: &StartButton, d: &mut CharDef) {
    let mut spec = spec.cloned().unwrap_or_default();
    if spec.anim.as_ref().is_none_or(|name| !anim_no.contains_key(name)) {
        spec.anim = POSES.iter().find(|pose| d.anims.contains_key(pose)).map(i32::to_string);
    }
    let state = if d.states.contains_key(&CHARGE_STATE) { overlay_block(d) + CHARGE_STATE } else { CHARGE_STATE };
    let mut code = charge_code(Some(&spec), anim_no, state);
    if start.taunts {
        let (first, last) = (TAUNTS.start(), TAUNTS.end());
        code.minus1 += &format!("[State -1, charge after the taunt]\ntype = ChangeState\nvalue = {state}\ntrigger1 = !IsHelper && command = \"{CHARGE_COMMAND}\" && power < powermax && StateNo = [{first},{last}] && Pos Y >= 0 && Time >= {TAUNT_HOLD_TICKS}\n\n");
    }
    if start.shared {
        code.minus1 = code.minus1.replace("trigger1 = ctrl", &format!("trigger1 = StateNo != {state} && ctrl"));
        code.states = code.states.replace("ctrl = 0\nvelset", "ctrl = 1\nvelset");
    }
    d.commands.extend(code.commands);
    d.movelist.extend(code.movelist);
    parse_states(&format!("[Statedef -1]\n\n{}{}", code.minus1, code.states), &mut d.states, true);
    d.charge_state = state;
}

pub(super) fn add_charge(nc: &NativeChar, spec: &MugenSpec, anim_no: &HashMap<String, i32>, d: &mut CharDef) {
    let declared = nc.abilities.as_ref().and_then(|abilities| abilities.charge.as_ref());
    let start = start_button(&spec.cmd.text);
    let own = declared.and_then(|charge| charge.state).or(start.locked).filter(|state| d.states.contains_key(state));
    let input = declared.and_then(|charge| charge.input.as_deref());
    match own {
        Some(state) => unlock(state, input.unwrap_or("/s"), d),
        None => install(declared, anim_no, &start, d),
    }
}

#[cfg(test)]
mod tests;
