use crate::support;
use crate::support::fighters::roster;
use std::collections::HashSet;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::commands::input_macro;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::Match;

fn extras(def: &CharDef) -> Vec<&ume_engine::chardef::MoveInfo> {
    def.movelist
        .iter()
        .filter(|entry| entry.command.starts_with("m_sig_"))
        .collect()
}

fn table() -> Vec<[String; 3]> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/i18n/fighter_lines.json"
    ))
    .unwrap();
    serde_json::from_str(&text).unwrap()
}

fn localized(rows: &[[String; 3]], text: &str) -> Option<[String; 3]> {
    rows.iter()
        .find(|row| row[1] == text || row[0] == text)
        .cloned()
}

fn arena(def: Arc<CharDef>) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def, 1, 0, 2);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    face_off(&mut m, 60.0);
    m
}

#[test]
fn every_roster_fighter_gains_two_localized_playable_abilities() {
    let rows = table();
    let mut names = HashSet::new();
    let mut descriptions = HashSet::new();
    for (nc, def) in roster() {
        let added = extras(&def);
        assert_eq!(
            added.len(),
            2,
            "{} needs an enhanced special and super",
            nc.id
        );
        let mut costs: Vec<f32> = added.iter().map(|entry| entry.cost).collect();
        costs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(costs, vec![300.0, 1000.0], "{} costs {:?}", nc.id, costs);
        for entry in &added {
            assert!(
                names.insert(entry.name.clone()),
                "{} duplicate ability name {}",
                nc.id,
                entry.name
            );
            assert!(
                def.ai_commands.contains(&entry.command),
                "{} AI never sees {}",
                nc.id,
                entry.command
            );
            let name = localized(&rows, &entry.name)
                .unwrap_or_else(|| panic!("{}: no translation for {}", nc.id, entry.name));
            assert!(name.iter().all(|cell| !cell.is_empty()), "{:?}", name);
            assert!(
                !entry.description.is_empty(),
                "{}: {} has no description",
                nc.id,
                entry.name
            );
            assert!(
                descriptions.insert(entry.description.clone()),
                "{} repeated a description",
                nc.id
            );
            let description = localized(&rows, &entry.description)
                .unwrap_or_else(|| panic!("{}: no description translation", nc.id));
            assert!(
                description.iter().all(|cell| !cell.is_empty()),
                "{:?}",
                description
            );
            let command = def
                .commands
                .iter()
                .find(|command| command.name == entry.command)
                .unwrap_or_else(|| panic!("{}: missing command {}", nc.id, entry.command));
            for facing in [1.0, -1.0] {
                assert!(
                    !input_macro(command, facing).is_empty(),
                    "{}: {} is not playable",
                    nc.id,
                    entry.name
                );
            }
            let state = def.states.get(&entry.state).unwrap_or_else(|| {
                panic!(
                    "{}: missing state {} for {}",
                    nc.id, entry.state, entry.name
                )
            });
            assert!(
                state
                    .controllers
                    .iter()
                    .any(|controller| controller.kind == "explod"),
                "{}: {} has VFX",
                nc.id,
                entry.name
            );
            assert!(
                state
                    .controllers
                    .iter()
                    .any(|controller| controller.kind == "playsnd"),
                "{}: {} has sound",
                nc.id,
                entry.name
            );
            assert!(
                state
                    .controllers
                    .iter()
                    .any(|controller| controller.kind == "envshake"),
                "{}: {} has impact",
                nc.id,
                entry.name
            );
            let deals = state
                .controllers
                .iter()
                .any(|controller| controller.kind == "hitdef" || controller.kind == "projectile");
            assert!(deals, "{}: {} has no hit", nc.id, entry.name);
        }
        for entry in &added {
            let mut m = arena(def.clone());
            let before = m.fighters[1].life;
            m.fighters[0].power = 3000.0;
            enter(&mut m, 0, entry.state);
            assert!(
                (m.fighters[0].power - (3000.0 - entry.cost)).abs() < 1.0,
                "{}: {} did not spend its meter",
                nc.id,
                entry.name
            );
            let mut landed = false;
            for _ in 0..280 {
                m.tick(&[0, 0]);
                landed |= m.fighters[0].move_contact > 0 || m.fighters[1].life < before;
                assert!(m.fighters[0].pos.x.is_finite() && m.fighters[0].pos.y.is_finite());
            }
            assert!(
                landed || m.fighters[1].life < before,
                "{}: {} never connected at close range",
                nc.id,
                entry.name
            );
            assert!(
                m.fighters[0].ctrl || m.fighters[0].move_type == 'H',
                "{}: {} never recovered control",
                nc.id,
                entry.name
            );
        }
    }
    assert!(names.len() >= 50, "every roster fighter has distinct names");
    assert!(
        descriptions.len() >= 50,
        "every roster fighter has distinct descriptions"
    );
}
