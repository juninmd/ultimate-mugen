use crate::chardef::{CharDef, MoveInfo, StateDef};
use crate::move_states::{
    command_controllers, hit_attr, move_roots, projectile_attr, state_change_targets,
    state_helpers, state_projectile_anims, state_uses_projectile,
};
use std::collections::HashSet;

const MAX_DEPTH: usize = 4;

const ENERGY_WORDS: &[&str] = &[
    "ki",
    "energy",
    "energia",
    "beam",
    "rayo",
    "rayo",
    "blast",
    "explos",
    "kame",
    "kamehameha",
    "taiyoken",
    "genki",
    "projectile",
    "projetil",
    "projétil",
    "fireball",
    "orb",
    "laser",
    "aura",
    "nova",
    "burst",
    "flame",
    "chama",
    "fogo",
    "fire",
];

const PHYSICAL_WORDS: &[&str] = &[
    "punch", "golpe", "kick", "chute", "jab", "strike", "soco", "slam", "throw", "agarr", "rush",
    "dash", "slide", "swing", "suplex", "claw", "headbutt", "heel", "elbow", "shoulder", "tackle",
    "dive",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveCategory {
    Physical,
    Energy,
}

fn normalized_tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect()
}

fn has_energy_word(text: &str) -> bool {
    normalized_tokens(text).iter().any(|token| {
        ENERGY_WORDS.iter().any(|word| {
            if word.len() <= 3 {
                token == word
            } else {
                token.starts_with(word) || token.contains(word)
            }
        })
    })
}

fn has_physical_word(text: &str) -> bool {
    normalized_tokens(text).iter().any(|token| {
        PHYSICAL_WORDS.iter().any(|word| {
            if word.len() <= 4 {
                token == word
            } else {
                token.starts_with(word) || token.contains(word)
            }
        })
    })
}

fn scan_text(text: &str, physical_seen: bool) -> (bool, bool) {
    (
        has_energy_word(text),
        has_physical_word(text) || physical_seen,
    )
}

fn state_has_damage(sd: &StateDef) -> bool {
    sd.controllers.iter().any(|c| c.kind == "hitdef")
}

fn helper_names(sd: &StateDef) -> Vec<String> {
    state_helpers(sd)
        .into_iter()
        .filter_map(|(_, name)| name)
        .collect()
}

fn state_tree(
    def: &CharDef,
    roots: &[i32],
    depth: usize,
    visited: &mut HashSet<i32>,
    out: &mut Vec<i32>,
) {
    if depth > MAX_DEPTH {
        return;
    }
    for &root in roots {
        if root < 0 || !visited.insert(root) {
            continue;
        }
        out.push(root);
        let Some(sd) = def.states.get(&root) else {
            continue;
        };
        let helpers: Vec<i32> = state_helpers(sd)
            .into_iter()
            .filter_map(|(state, _)| state)
            .collect();
        let changes = state_change_targets(sd);
        state_tree(def, &helpers, depth + 1, visited, out);
        state_tree(def, &changes, depth + 1, visited, out);
    }
}

fn energy_from_state_tree(def: &CharDef, roots: &[i32]) -> (bool, bool) {
    let mut visited = HashSet::new();
    let mut states = Vec::new();
    state_tree(def, roots, 0, &mut visited, &mut states);
    let mut energy = false;
    let mut physical = false;
    for id in &states {
        let Some(sd) = def.states.get(id) else {
            continue;
        };
        if state_uses_projectile(sd) || !state_projectile_anims(sd).is_empty() {
            energy = true;
        }
        for c in &sd.controllers {
            if c.kind == "hitdef" {
                if let Some(attr) = hit_attr(c) {
                    if projectile_attr(&attr) {
                        energy = true;
                    }
                }
            }
            if c.kind == "helper" {
                if let Some(target) = c.param("stateno").and_then(crate::move_states::param_id) {
                    if target >= 0 && def.states.get(&target).is_some_and(state_has_damage) {
                        energy = true;
                    }
                }
            }
        }
        for name in helper_names(sd) {
            let (e, p) = scan_text(&name, false);
            energy |= e;
            physical |= p;
        }
    }
    (energy, physical)
}

fn command_texts(def: &CharDef, mv: &MoveInfo) -> Vec<String> {
    let mut texts = vec![mv.name.clone(), mv.command.clone(), mv.description.clone()];
    for (_, c) in command_controllers(def, &mv.command) {
        if !c.label.is_empty() {
            texts.push(c.label.clone());
        }
        if let Some(raw) = c.raw("name") {
            texts.push(raw.trim().trim_matches('"').to_string());
        }
    }
    if mv.state >= 0 {
        if let Some(sd) = def.states.get(&mv.state) {
            texts.extend(helper_names(sd));
        }
    }
    texts
}

pub fn category(def: &CharDef, mv: &MoveInfo) -> MoveCategory {
    let roots = move_roots(def, mv);
    let (mut energy, mut physical) = energy_from_state_tree(def, &roots);
    for text in command_texts(def, mv) {
        let (e, p) = scan_text(&text, false);
        if e {
            energy = true;
        }
        if p {
            physical = true;
        }
    }
    if energy && !physical {
        return MoveCategory::Energy;
    }
    if physical && !energy {
        return MoveCategory::Physical;
    }
    if energy {
        MoveCategory::Energy
    } else {
        MoveCategory::Physical
    }
}

#[cfg(test)]
#[path = "move_class_tests.rs"]
mod tests;
