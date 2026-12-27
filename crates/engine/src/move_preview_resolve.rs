use crate::chardef::{CharDef, MoveInfo, Source};
use crate::move_states::{
    change_anims, is_generic_anim, move_roots, state_change_targets, state_header_anim,
    state_helpers, state_projectile_anims,
};
use std::collections::HashSet;

const MAX_DEPTH: usize = 6;

const HELPER_ENERGY_WORDS: &[&str] = &[
    "beam",
    "kame",
    "ki ",
    " ki",
    "blast",
    "energy",
    "energia",
    "genki",
    "taiyoken",
    "dragon",
    "flame",
    "fogo",
    "fire",
    "wave",
    "onda",
    "orb",
    "sphere",
    "esfera",
    "nova",
    "burst",
    "explos",
    "laser",
    "lightning",
    "thunder",
    "shock",
    "aura",
    "muzzle",
    "stream",
    "head",
    "hadou",
    "hado",
    "zero",
    "cannon",
];
const HELPER_LOW_WORDS: &[&str] = &[
    "charge", "teleport", "flash", "portrait", "slow", "dust", "spark", "trail", "ring", "smoke",
    "wind", "viento", "fx", "hit", "aura", "guard", "shield",
];

#[derive(Clone, Copy)]
struct Pick {
    anim: i32,
    score: i32,
    order: usize,
}

fn helper_words(text: &str) -> (bool, bool) {
    let lower = text.to_lowercase();
    let energy = HELPER_ENERGY_WORDS.iter().any(|w| lower.contains(w));
    let low = HELPER_LOW_WORDS.iter().any(|w| lower.contains(w));
    (energy, low)
}

fn helper_boost(name: Option<&str>) -> i32 {
    let Some(name) = name else { return 0 };
    let lower = name.to_lowercase();
    if lower.contains("charge") || lower.contains("skip") {
        return -6;
    }
    let (energy, low) = helper_words(&lower);
    if energy && !low {
        5
    } else if energy {
        -2
    } else if lower.contains("teleport") || lower.contains("portrait") || lower.contains("slow") {
        -12
    } else {
        0
    }
}

fn shared_anim(def: &CharDef, id: i32) -> bool {
    def.source == Source::Mugen
        && def
            .states
            .values()
            .filter(|sd| sd.id >= 0 && state_header_anim(sd) == Some(id))
            .count()
            > 1
}

fn anim_ok(def: &CharDef, id: i32) -> bool {
    id >= 0
        && def.anims.get(&id).is_some_and(|a| {
            a.frames
                .iter()
                .any(|f| def.sprites.contains_key(&(f.group, f.index)))
        })
}

fn base_score(def: &CharDef, id: i32, boost: i32, kind: i32) -> i32 {
    let generic = is_generic_anim(id);
    let shared = shared_anim(def, id);
    let base = match kind {
        0 => {
            if generic {
                12
            } else if shared {
                25
            } else {
                50
            }
        }
        1 => {
            if generic {
                8
            } else if shared {
                22
            } else {
                55
            }
        }
        _ => {
            if generic {
                4
            } else if shared {
                34
            } else {
                44
            }
        }
    };
    base + boost
}

fn consider(best: &mut Option<Pick>, def: &CharDef, id: i32, score: i32, order: &mut usize) {
    if !anim_ok(def, id) {
        return;
    }
    let pick = Pick {
        anim: id,
        score,
        order: *order,
    };
    *order += 1;
    if best.is_none_or(|b| pick.score > b.score || (pick.score == b.score && pick.order < b.order))
    {
        *best = Some(pick);
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_state(
    def: &CharDef,
    state: i32,
    depth: usize,
    boost: i32,
    via_helper: bool,
    visited: &mut HashSet<i32>,
    best: &mut Option<Pick>,
    order: &mut usize,
) {
    if depth > MAX_DEPTH || state < 0 || !visited.insert(state) {
        return;
    }
    let Some(sd) = def.states.get(&state) else {
        return;
    };
    let penalty = depth as i32 * 2;
    let header = state_header_anim(sd);
    if let Some(id) = header {
        let kind = if via_helper { 2 } else { 0 };
        let score = base_score(def, id, boost, kind) - penalty;
        consider(best, def, id, score, order);
    }
    let mut seen_change = Vec::new();
    for id in change_anims(sd) {
        if header == Some(id) || seen_change.contains(&id) {
            continue;
        }
        seen_change.push(id);
        let kind = if via_helper { 2 } else { 1 };
        let score = base_score(def, id, boost, kind) - penalty;
        consider(best, def, id, score, order);
    }
    for id in state_projectile_anims(sd) {
        let score = base_score(def, id, boost, 2) - penalty;
        consider(best, def, id, score, order);
    }
    for (helper_state, name) in state_helpers(sd) {
        if let Some(hs) = helper_state {
            let hboost = booster_for_helper(boost, name.as_deref());
            let mut local = HashSet::new();
            local.insert(state);
            collect_state(def, hs, depth + 1, hboost, true, &mut local, best, order);
        }
    }
    for target in state_change_targets(sd) {
        if target == 0 {
            continue;
        }
        collect_state(
            def,
            target,
            depth + 1,
            boost,
            via_helper,
            visited,
            best,
            order,
        );
    }
}

fn booster_for_helper(parent: i32, name: Option<&str>) -> i32 {
    let own = helper_boost(name);
    let combined = parent + own;
    combined.clamp(-200, 12)
}

pub(crate) fn resolve_anim(def: &CharDef, mv: &MoveInfo) -> Option<i32> {
    let roots = move_roots(def, mv);
    let mut best: Option<Pick> = None;
    let mut order = 0usize;
    for (index, root) in roots.into_iter().enumerate() {
        let mut visited = HashSet::new();
        collect_state(
            def,
            root,
            0,
            -(index as i32) * 20,
            false,
            &mut visited,
            &mut best,
            &mut order,
        );
    }
    best.map(|p| p.anim)
}
