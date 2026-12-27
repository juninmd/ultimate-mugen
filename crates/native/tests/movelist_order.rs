use serde_json::json;
use ume_engine::move_class::MoveCategory;
use ume_engine::move_order::organize;
use ume_engine::move_preview::{anim_id, preview_anim};
use ume_native::{compile_native, parse_char};

fn fixture() -> ume_engine::chardef::CharDef {
    let kit = json!({
        "format": "umf/2",
        "id": "movelist_fixture",
        "name": "Movelist Fixture",
        "series": "test",
        "author": "test",
        "color": "#44ccff",
        "art": { "type": "rig" },
        "anims": {
            "idle": { "frames": [{ "pose": "a", "ticks": 4 }] },
            "cut": { "frames": [{ "pose": "a", "ticks": 8 }] },
            "blast": { "frames": [{ "pose": "b", "ticks": 8 }] },
            "orb": { "frames": [{ "pose": "c", "ticks": 4 }] }
        },
        "moves": [
            { "id": "jab", "name": "Snap Jab", "input": "x", "kind": "normal", "anim": "cut", "hits": [{ "at": 2, "damage": 20 }] },
            { "id": "rush", "name": "Rush Strike", "input": "y", "kind": "normal", "anim": "cut", "hits": [{ "at": 3, "damage": 30 }] },
            { "id": "fire", "name": "Ki Blast", "input": "~D, DF, F, x", "kind": "special", "anim": "cut", "cost": 300,
              "projectile": { "at": 3, "anim": "orb", "speed": [5, 0], "offset": [30, -50], "damage": 40 } },
            { "id": "beam", "name": "Beam Cannon", "input": "~D, DF, F, y", "kind": "super", "anim": "blast", "cost": 1000,
              "hits": [{ "at": 2, "damage": 80 }] }
        ]
    });
    compile_native(&parse_char(&kit.to_string()).unwrap(), 1, false)
}

#[test]
fn native_moves_are_sorted_by_cost_into_physical_and_energy_sections() {
    let def = fixture();
    let sections = organize(&def, &def.movelist);
    let names =
        |v: &[&ume_engine::chardef::MoveInfo]| v.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
    let physical = names(&sections.physical);
    assert!(physical.contains(&"Snap Jab".to_string()));
    assert!(physical.contains(&"Rush Strike".to_string()));
    let energy = names(&sections.energy);
    assert!(energy.contains(&"Ki Blast".to_string()));
    assert!(energy.contains(&"Beam Cannon".to_string()));
    assert!(
        energy.iter().position(|n| n == "Ki Blast")
            < energy.iter().position(|n| n == "Beam Cannon")
    );
    for section in [&sections.physical, &sections.energy] {
        for pair in section.windows(2) {
            assert!(
                pair[0].cost < pair[1].cost
                    || (pair[0].cost == pair[1].cost
                        && pair[0].name.to_lowercase() <= pair[1].name.to_lowercase()),
                "{} then {}",
                pair[0].name,
                pair[1].name
            );
        }
    }
}

#[test]
fn native_projectile_and_beam_are_energy_while_strikes_are_physical() {
    let def = fixture();
    let jab = def.movelist.iter().find(|m| m.name == "Snap Jab").unwrap();
    let rush = def
        .movelist
        .iter()
        .find(|m| m.name == "Rush Strike")
        .unwrap();
    let fire = def.movelist.iter().find(|m| m.name == "Ki Blast").unwrap();
    let beam = def
        .movelist
        .iter()
        .find(|m| m.name == "Beam Cannon")
        .unwrap();
    assert_eq!(
        ume_engine::move_class::category(&def, jab),
        MoveCategory::Physical
    );
    assert_eq!(
        ume_engine::move_class::category(&def, rush),
        MoveCategory::Physical
    );
    assert_eq!(
        ume_engine::move_class::category(&def, fire),
        MoveCategory::Energy
    );
    assert_eq!(
        ume_engine::move_class::category(&def, beam),
        MoveCategory::Energy
    );
}

#[test]
fn native_preview_uses_the_move_pose_not_the_projectile() {
    let def = fixture();
    let fire = def.movelist.iter().find(|m| m.name == "Ki Blast").unwrap();
    let header: i32 = def.states[&fire.state]
        .param("anim")
        .unwrap()
        .raw
        .parse()
        .unwrap();
    assert_eq!(anim_id(&def, fire), Some(header));
    let anim = preview_anim(&def, fire).unwrap();
    assert_eq!(anim.id, header);
    let beam = def
        .movelist
        .iter()
        .find(|m| m.name == "Beam Cannon")
        .unwrap();
    assert!(preview_anim(&def, beam).is_some());
}
