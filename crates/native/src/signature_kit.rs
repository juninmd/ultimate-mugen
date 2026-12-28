use super::signature_moves::{build_special, build_super};
use super::signature_text::{element_of, move_texts};
use super::types::{NativeChar, NativeMove};
use std::collections::{HashMap, HashSet};
use ume_engine::chardef::CharDef;

const EXTRA_BLOCK: i32 = 50_000;
const SPECIAL_INPUTS: [&str; 10] = [
    "~D, DF, F, x+y",
    "~D, DB, B, x+y",
    "~D, DF, F, y+z",
    "~D, DF, F, a+b",
    "~D, DB, B, y+z",
    "~D, DF, F, x+z",
    "~D, DB, B, a+b",
    "~B, D, DB, x+y",
    "~F, D, DF, y+z",
    "~D, DF, F, a+c",
];
const SUPER_INPUTS: [&str; 8] = [
    "~D, DF, F, D, DF, F, a+x",
    "~D, DF, F, D, DF, F, y+z",
    "~D, DB, B, D, DB, B, a+b",
    "~D, DB, B, D, DB, B, x+y",
    "~D, DF, F, D, DF, F, a+c",
    "~D, DB, B, D, DB, B, y+z",
    "~D, DF, F, D, DF, F, b+c",
    "~D, DB, B, D, DB, B, a+x",
];

fn input_key(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn taken_inputs(nc: &NativeChar) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut add = |input: &str| {
        let key = input_key(input);
        if !key.is_empty() {
            out.insert(key);
        }
    };
    for m in &nc.moves {
        add(&m.input);
    }
    if let Some(abilities) = &nc.abilities {
        for input in [
            abilities.fly.as_ref().and_then(|a| a.input.as_deref()),
            abilities.teleport.as_ref().and_then(|a| a.input.as_deref()),
            abilities
                .super_speed
                .as_ref()
                .and_then(|a| a.input.as_deref()),
            abilities.charge.as_ref().and_then(|a| a.input.as_deref()),
        ]
        .into_iter()
        .flatten()
        {
            add(input);
        }
        for form in &abilities.forms {
            for m in &form.moves {
                add(&m.input);
            }
        }
    }
    if let Some(helpers) = &nc.helpers {
        if let Some(clones) = &helpers.clones {
            add(&clones.input);
        }
        if let Some(stand) = &helpers.stand {
            if let Some(input) = &stand.input {
                add(input);
            }
            for m in &stand.moves {
                if let Some(input) = &m.input {
                    add(input);
                }
            }
        }
    }
    if let Some(scripts) = &nc.scripts {
        for command in &scripts.commands {
            add(&command.input);
        }
    }
    out
}

fn pick_input(candidates: &[&str], taken: &mut HashSet<String>) -> String {
    for candidate in candidates {
        if taken.insert(input_key(candidate)) {
            return (*candidate).to_string();
        }
    }
    let mut suffix = 0;
    loop {
        let candidate = format!("~D, DF, F, D, DF, F, x+y+{}", suffix);
        if taken.insert(input_key(&candidate)) {
            return candidate;
        }
        suffix += 1;
    }
}

pub(super) fn unique_id(nc: &NativeChar, base: &str) -> String {
    let existing: HashSet<&str> = nc
        .moves
        .iter()
        .map(|m| m.id.as_str())
        .chain(
            nc.abilities
                .iter()
                .flat_map(|a| a.forms.iter())
                .flat_map(|f| f.moves.iter().map(|m| m.id.as_str())),
        )
        .collect();
    if !existing.contains(base) {
        return base.to_string();
    }
    let mut suffix = 2;
    loop {
        let candidate = format!("{base}_{suffix}");
        if !existing.contains(candidate.as_str()) {
            return candidate;
        }
        suffix += 1;
    }
}

fn usable_source(m: &NativeMove) -> bool {
    !m.input.trim().is_empty()
        && matches!(m.when.as_deref(), None | Some("stand"))
        && (m.projectile.is_some() || !m.hits.is_empty())
}

fn base_special(nc: &NativeChar) -> Option<NativeMove> {
    let mut sources: Vec<&NativeMove> = nc
        .moves
        .iter()
        .filter(|m| matches!(m.kind.as_str(), "special" | "finisher") && usable_source(m))
        .collect();
    sources.sort_by_key(|m| (m.projectile.is_none(), m.id.clone()));
    sources.first().map(|m| (*m).clone())
}

fn base_super(nc: &NativeChar) -> Option<NativeMove> {
    nc.moves
        .iter()
        .find(|m| m.kind == "super" && usable_source(m))
        .or_else(|| {
            nc.moves
                .iter()
                .find(|m| matches!(m.kind.as_str(), "special" | "finisher") && usable_source(m))
        })
        .cloned()
        .or_else(|| base_special(nc))
}

fn extra_moves(nc: &NativeChar) -> Vec<NativeMove> {
    let Some(special_source) = base_special(nc) else {
        return vec![];
    };
    let Some(super_source) = base_super(nc) else {
        return vec![];
    };
    let element = element_of(nc);
    let (special_name, super_name, special_desc, super_desc) = move_texts(&nc.name, element);
    let mut taken = taken_inputs(nc);
    let special_input = pick_input(&SPECIAL_INPUTS, &mut taken);
    let super_input = pick_input(&SUPER_INPUTS, &mut taken);
    let special = build_special(
        nc,
        &special_source,
        &special_name,
        &special_desc,
        element,
        special_input,
    );
    let super_move = build_super(
        nc,
        &super_source,
        &special,
        &super_name,
        &super_desc,
        element,
        super_input,
    );
    vec![special, super_move]
}

pub(super) fn append(nc: &NativeChar, anim_no: &HashMap<String, i32>, d: &mut CharDef) {
    if nc.moves.is_empty() || nc.anims.get("idle").is_none() {
        return;
    }
    let moves = extra_moves(nc);
    if moves.is_empty() {
        return;
    }
    let mut extra = nc.clone();
    extra.moves = moves;
    extra.abilities = None;
    extra.scripts = None;
    extra.helpers = None;
    extra.passives = None;
    extra.moves = extra
        .moves
        .into_iter()
        .map(|mut m| {
            m.cancels = None;
            m
        })
        .collect();
    let (mut commands, mut minus1, mut cns) =
        (vec![], String::from("[Statedef -1]\n\n"), String::new());
    let (movelist, _) = super::compile_moves::compile_moves(
        &extra,
        anim_no,
        EXTRA_BLOCK,
        "",
        &mut commands,
        &mut minus1,
        &mut cns,
    );
    let text = format!("{minus1}{cns}");
    ume_engine::cns::parse_states(&text, &mut d.states, true);
    d.commands.extend(commands);
    d.ai_commands
        .extend(movelist.iter().map(|entry| entry.command.clone()));
    d.movelist.extend(movelist);
}
