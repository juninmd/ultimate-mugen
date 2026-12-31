use crate::additions_tests::{kfm, layered};
use crate::parity::{self, sim, Outcome};
use crate::routes::Route;
use crate::{bundle, routes};
use serde_json::{json, Value};
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::snapshot;

const FAR: [f64; 2] = [-10.0, -40.0];

fn thunder(damage: i32) -> Value {
    json!({
        "id": "thunder", "name": "Thunder", "input": "~D, D, a", "kind": "special", "anim": "200",
        "projectile": {"at": 1, "anim": "strike", "hitAnim": "strike", "speed": [0, 0], "offset": FAR, "damage": damage, "postype": "p2", "removeTime": 20, "scale": 2.0},
        "vfx": [{"at": 1, "anim": "strike", "offset": [0, -40]}],
    })
}

fn strike() -> Value {
    let phase = |phase: f64| json!({"effect": {"type": "pixel", "shape": "impact", "element": "lightning", "color": "#6ac8ff", "size": 30, "phase": phase}, "ticks": 8});
    json!({"strike": {"frames": [phase(0.3), phase(0.6)]}})
}

fn fighter(name: &str, extra: Value) -> Arc<CharDef> {
    let (_folder, loaded) = layered(name, extra).unwrap();
    Arc::new(bundle::compile(&loaded, 1, true).unwrap())
}

fn played(def: &Arc<CharDef>, command: &str) -> Outcome {
    let found = def
        .movelist
        .iter()
        .find(|m| m.command == command)
        .expect("in the move list");
    let route = Route {
        command: command.into(),
        input: found.input.clone(),
        state: found.state,
        when: "stand",
        cost: 0,
    };
    sim::run(def, &route, sim::LONG_TICKS).outcome
}

#[test]
fn a_native_move_with_an_engine_effect_strikes_where_the_foe_stands() {
    let def = fighter("effect", json!({"anims": strike(), "moves": [thunder(70)]}));
    let result = played(&def, "m_thunder");
    assert_eq!(
        result.damage, 70.0,
        "the effect has no art file, yet it hits on top of the foe: {:?}",
        result.states
    );
}

#[test]
fn attack_power_survives_an_author_who_sets_the_multiplier_every_tick() {
    let dampener =
        "[Statedef -2]\n[State -2, author]\ntype = AttackMulSet\ntrigger1 = 1\nvalue = .5\n";
    let def = fighter(
        "attack",
        json!({"anims": strike(), "moves": [thunder(70)], "mugenConstants": {"data.attack": 200}, "scripts": {"cns": [dampener]}}),
    );
    assert_eq!(
        played(&def, "m_thunder").damage,
        70.0,
        "200% attack times the author's 0.5"
    );
}

#[test]
fn a_new_size_scales_the_whole_fighter_and_leaves_the_original_comparison_alone() {
    let (_folder, loaded) = layered("scale", json!({"mugenScale": 1.6})).unwrap();
    let full = Arc::new(bundle::compile(&loaded, 1, true).unwrap());
    let base = Arc::new(bundle::compile_base(&loaded, 1, true).unwrap());
    let src = kfm();
    let sources = ume_engine::loader::read_mugen_sources(&src.vfs, &src.def).unwrap();
    let orig = Arc::new(bundle::original(sources.clone()));
    assert!(
        (orig.local_w / full.local_w - 1.6).abs() < 0.01,
        "{} then {}",
        orig.local_w,
        full.local_w
    );
    assert!(
        (full.units() - orig.units()).abs() < 0.01,
        "the fight still draws both at the standard height"
    );
    assert_eq!(
        (full.scale_x, full.scale_y),
        (orig.scale_x, orig.scale_y),
        "the author's own scale is untouched"
    );
    let report = parity::parity(
        "kfm",
        &orig,
        &base,
        &full,
        &routes::routes(&sources, &orig.commands),
    );
    assert!(report.identical, "{}", report.markdown());
}

#[test]
fn a_size_out_of_range_is_refused() {
    let error = layered("huge", json!({"mugenScale": 40}))
        .err()
        .expect("must be refused");
    assert!(error.contains("mugenScale"), "{error}");
}

#[test]
fn passives_reach_a_converted_fighter() {
    let def = fighter(
        "passive",
        json!({"passives": {"meterRegen": 1.0, "rage": {"maxMultiplier": 1.5}}}),
    );
    assert!(!def.passives.is_empty());
}

#[test]
fn a_compact_sound_is_read_when_the_wav_is_missing() {
    let (folder, loaded) = layered("sound", json!({})).unwrap();
    let sprites = folder.0.join("bundle/sprites");
    let wav = std::fs::read_dir(&sprites)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.extension().is_some_and(|x| x == "wav"))
        .expect("kfm has sounds");
    let before = bundle::compile(&loaded, 1, true).unwrap().sounds.len();
    std::fs::rename(&wav, wav.with_extension("ogg")).unwrap();
    assert_eq!(
        bundle::compile(&loaded, 1, true).unwrap().sounds.len(),
        before
    );
}

#[test]
fn a_bigger_fighter_is_drawn_bigger_in_the_evidence() {
    let tall = |stature: f32| {
        let (_folder, mut loaded) = layered(&format!("tall-{stature}"), json!({})).unwrap();
        loaded.fighter.mugen.as_mut().unwrap().stature = Some(stature);
        let def = Arc::new(bundle::compile(&loaded, 1, true).unwrap());
        let mut m = ume_engine::matchs::Match::new(
            ume_engine::common::common_def(),
            None,
            ume_engine::common::flat_stage(),
        );
        m.add_player(def.clone(), 0, 0, 1);
        m.add_player(def, 1, 0, 2);
        m.start_round();
        let shot = snapshot::frame(&m, false);
        let sky = shot.pixel(0, 0);
        (0..snapshot::H)
            .find(|&y| (0..snapshot::W).any(|x| shot.pixel(x, y) != sky))
            .unwrap()
    };
    assert!(tall(1.5) + 20 < tall(1.0), "the head reaches higher");
}

#[test]
fn a_blink_on_the_first_frame_ends_on_the_other_side_of_the_foe() {
    let step = json!({"id": "step", "name": "Step", "input": "~D, D, b", "kind": "special", "anim": "200", "blink": {"at": 1, "to": "behind", "gap": 40}});
    let def = fighter("blink", json!({"moves": [step]}));
    let found = def
        .movelist
        .iter()
        .find(|m| m.command == "m_step")
        .expect("in the move list");
    let route = Route {
        command: "m_step".into(),
        input: found.input.clone(),
        state: found.state,
        when: "stand",
        cost: 0,
    };
    let mut behind = false;
    sim::play(&def, &route, 40, |m, _| {
        behind = m.fighters[0].pos.x > m.fighters[1].pos.x
    });
    assert!(
        behind,
        "a second jump on the next tick would bring the fighter back"
    );
}

#[test]
fn a_new_name_on_the_menu_keeps_the_name_the_author_checks_in_the_code() {
    let def = fighter(
        "renamed",
        json!({"name": "Dragon Legend", "author": "Somebody; UMF conversion"}),
    );
    let original = kfm();
    let sources = ume_engine::loader::read_mugen_sources(&original.vfs, &original.def).unwrap();
    assert_eq!(
        (
            def.name.as_str(),
            def.display_name.as_str(),
            def.author.as_str()
        ),
        (
            sources.name.as_str(),
            "Dragon Legend",
            sources.author.as_str()
        )
    );
}
