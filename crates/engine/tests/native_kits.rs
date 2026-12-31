use crate::support::fighters::{fighter, native as load};
use std::collections::HashSet;

const KIT: [&str; 16] = [
    "kaito", "shion", "akio", "suzume", "bruno", "sylene", "volta", "lian", "garan", "marlow",
    "kaname", "jin", "daichi", "valdric", "haruki", "oboro",
];

#[test]
fn toolkit_ids_and_inputs_do_not_collide() {
    for id in KIT {
        let nc = load(id);
        let mut ids = HashSet::new();
        let mut inputs = HashSet::new();
        let forms = nc
            .abilities
            .iter()
            .flat_map(|a| a.forms.iter())
            .flat_map(|f| f.moves.iter());
        for m in nc.moves.iter().chain(forms) {
            assert!(ids.insert(m.id.clone()), "{id} duplicate id {}", m.id);
        }
        for m in nc.moves.iter().filter(|m| m.rekka.is_none()) {
            let key = format!(
                "{}|{}|{:?}",
                m.input,
                m.when.as_deref().unwrap_or("stand"),
                m.requires.as_ref().map(|r| (&r.distance, &r.enemy_state))
            );
            assert!(
                inputs.insert(key),
                "{id} duplicate input {} for {}",
                m.input,
                m.id
            );
        }
    }
}

#[test]
fn toolkit_compiles_and_reaches_the_move_list() {
    for id in KIT {
        let (nc, def) = fighter(id);
        for m in nc.moves.iter().filter(|m| {
            m.id.starts_with("ex_")
                || m.id.starts_with("ult_")
                || m.id == "launcher"
                || m.id == "escape_burst"
        }) {
            assert!(
                def.movelist.iter().any(|e| e.name == m.name),
                "{id} movelist {}",
                m.name
            );
        }
        assert!(def.ai_commands.len() >= nc.moves.len(), "{id} ai commands");
        if nc.moves.iter().any(|m| m.id.starts_with("ult_")) {
            assert!(def.forms.len() >= 2, "{id} awakening and ascended forms");
        }
    }
}
