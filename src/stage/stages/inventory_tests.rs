use super::*;

#[test]
fn builtin_catalog_has_thirty_three_unique_native_stages() {
    let entries = builtin();
    let expected = 33 + usize::from(cfg!(feature = "model3d"));
    assert_eq!(
        entries.len(),
        expected,
        "7 core + 15 wonders + 6 frontier + 5 street stages (+ airport3d)"
    );
    let mut ids: Vec<_> = entries.iter().map(|entry| entry.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), expected);
    for id in frontiers::FRONTIER_IDS
        .iter()
        .chain(streets::STREET_IDS.iter())
    {
        assert!(entries.iter().any(|entry| entry.id == *id), "missing {id}");
    }
    for entry in &entries {
        let stage = (entry.build)();
        assert_eq!(stage.id, entry.id);
        assert!(!entry.name.trim().is_empty());
        assert!(entry.thumb.iter().all(|c| c.iter().any(|v| *v > 0)));
    }
}

#[test]
fn registry_exposes_every_selectable_stage_with_its_metadata() {
    let registry = crate::data::registry::Registry::new();
    let all = crate::stage_data::builtin_all();
    assert_eq!(registry.stages.len(), all.len());
    for entry in &all {
        let key = format!("native:{}", entry.id);
        let found = registry
            .stages
            .iter()
            .find(|stage| stage.key == key)
            .unwrap_or_else(|| panic!("stage {key} missing from registry"));
        assert_eq!(found.name, entry.name);
        assert!(!found.mugen);
        assert!(
            meta::meta(&entry.id).is_some(),
            "metadata missing for {}",
            entry.id
        );
    }
    for id in frontiers::FRONTIER_IDS {
        assert!(registry
            .stages
            .iter()
            .any(|stage| stage.key == format!("native:{id}")));
    }
    assert!(registry
        .stages
        .iter()
        .any(|stage| stage.key == "native:example"));
}

#[test]
fn prompts_file_records_prompts_and_animations_for_every_native_stage() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/stages/prompts.json"
    ))
    .expect("prompts.json");
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid prompts.json");
    let native: Vec<String> = builtin().into_iter().map(|entry| entry.id).collect();
    for id in native.iter().chain(std::iter::once(&"example".to_string())) {
        assert!(
            value["prompts"]
                .get(id)
                .and_then(|v| v.as_str())
                .is_some_and(|p| !p.is_empty()),
            "missing prompt for {id}"
        );
        assert!(
            value["animations"].get(id).is_some(),
            "missing animation metadata for {id}"
        );
    }
    let animations = &value["animations"];
    for id in frontiers::FRONTIER_IDS {
        let entry = &animations[id];
        assert_eq!(entry["size"], "1672x941");
        assert!(entry["event"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(entry["prompt_summary"]
            .as_str()
            .is_some_and(|s| !s.is_empty()));
    }
}
