use crate::support::fighters::{compiled, native as load};
use ume_engine::ai::Ai;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::InputSource;
use ume_engine::matchs::Match;

const NPCS: [(&str, &str); 5] = [
    ("npc_brute", "bruno"),
    ("npc_razor", "suzume"),
    ("npc_spitfire", "akio"),
    ("npc_colossus", "daichi"),
    ("npc_phantom", "jin"),
];

#[test]
fn story_npcs_are_hidden_and_listed_in_the_index() {
    let index: Vec<String> = serde_json::from_str(
        &std::fs::read_to_string(format!(
            "{}/../../assets/chars/index.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap(),
    )
    .unwrap();
    for (id, _) in NPCS {
        let nc = load(id);
        assert!(nc.npc && !nc.boss, "{id} is an npc, not an arcade boss");
        assert!(
            index.iter().any(|entry| entry == id),
            "{id} missing from index.json"
        );
        assert!(!compiled(id).boss, "{id} must not get boss empowerment");
    }
}

#[test]
fn every_npc_has_its_own_sprites_and_palettes() {
    for (id, base) in NPCS {
        let (npc, origin) = (load(id), load(base));
        assert_eq!(npc.sprite_dir(), id, "{id} must use its own sprite set");
        let report = ume_native::audit_native_sprite_frames(&npc);
        assert_eq!(report["avatar"], true, "{id} must have its own portrait");
        for anim in report["animations"].as_array().unwrap() {
            for frame in anim["frames"].as_array().unwrap() {
                if frame["resolution"] == "procedural-effect" {
                    continue;
                }
                assert_eq!(frame["resolution"], "exact", "{id}: {frame}");
                let file = std::path::Path::new(frame["file"].as_str().unwrap());
                assert_eq!(
                    file.parent()
                        .and_then(std::path::Path::file_name)
                        .and_then(|name| name.to_str()),
                    Some(id)
                );
            }
        }
        assert_ne!(
            npc.palettes[0], origin.palettes[0],
            "{id} keeps the base palette"
        );
        assert_ne!(
            npc.palettes[0], npc.palettes[1],
            "{id} has two identical palettes"
        );
    }
}

#[test]
fn a_hero_survives_a_wave_of_four_thugs_without_the_simulation_breaking() {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.team_simul = true;
    m.add_player(compiled("kaito"), 0, 0, 1);
    for (id, _) in NPCS.iter().take(4) {
        m.add_player(compiled(id), 1, 0, 1);
    }
    m.start_round();
    let mut ais: Vec<Ai> = (0..5).map(|slot| Ai::new(4, 20 + slot as u32)).collect();
    for _ in 0..1800 {
        let bits: Vec<u32> = ais
            .iter_mut()
            .enumerate()
            .map(|(slot, ai)| ai.poll(&m, slot))
            .collect();
        m.tick(&bits);
    }
    for f in m.fighters.iter().filter(|f| !f.is_helper) {
        assert!(
            f.life.is_finite() && f.pos.x.is_finite() && f.pos.y.is_finite(),
            "{} went non-finite",
            f.id
        );
        assert!(f.life <= f.life_max);
    }
}
