use super::*;
use crate::exact::pack::{act_name, SffMeta};
use crate::exact::{thumbnail, SpriteMeta};
use crate::{encode_sprite_pack, insert_sprite_pack};
use serde_json::json;
use ume_formats::png_encode::encode_palette_png;

const CNS: &str = "[Data]\nlife = 850\nattack = 120\n[Statedef 200]\ntype = S\n[State 200, 1]\ntype = HitDef\ntrigger1 = 1\n[ State 200, 2 ]\ntype = Null\ntrigger1 = 1\n[Velocity]\nwalk.fwd = 3.5\n";

fn fighter(id: &str) -> NativeChar {
    let frame = |i: i32| json!({"g": 0, "i": i, "t": 5});
    serde_json::from_value(json!({
        "format": "umf/2", "id": id, "name": "Probe", "series": "Test", "author": "Test", "color": "#112233",
        "art": {"type": "pixel"}, "anims": {}, "moves": [], "winQuote": "Done.",
        "mugen": {
            "cns": {"name": "a.cns", "text": CNS}, "cmd": {"name": "a.cmd", "text": "[Command]\nname = \"a\"\ncommand = a\n"},
            "anims": {"0": {"frames": [frame(0), frame(1)]}, "181": {"frames": [frame(2)]}, "200": {"frames": [frame(3)]}}
        }
    }))
    .unwrap()
}

fn grey(value: u8) -> Vec<u8> {
    let mut colors = [[0, 0, 0, 255]; 256];
    colors[1] = [value, value, value, 255];
    encode_palette_png(2, 2, &[1, 1, 1, 1], &colors, 1)
}

fn install(id: &str, pictures: &[(i32, i32, Option<u8>)]) {
    let sprites = pictures
        .iter()
        .map(|&(g, i, value)| SpriteMeta {
            g,
            i,
            size: [2, 2],
            file: value.map(|_| format!("s{g}_{i}.png")),
            ..Default::default()
        })
        .collect();
    let meta = PackMeta {
        sff: SffMeta {
            version: 1,
            palettes: vec![],
            sprites,
        },
        sounds: vec![[5, 0]],
        acts: vec![1],
    };
    let red: Vec<u8> = [255u8, 0, 0].repeat(256);
    let mut files = vec![
        (META.to_string(), serde_json::to_vec(&meta).unwrap()),
        (act_name(1), red),
        ("snd_5_0.wav".to_string(), vec![1; 64]),
    ];
    files.extend(
        pictures
            .iter()
            .filter_map(|&(g, i, value)| Some((format!("s{g}_{i}.png"), grey(value?)))),
    );
    insert_sprite_pack(id, &encode_sprite_pack(id, &files).unwrap()).unwrap();
}

fn colour(sprite: &ume_engine::chardef::Sprite) -> [u8; 4] {
    sprite.image.as_ref().unwrap().rgba()[..4]
        .try_into()
        .unwrap()
}

#[test]
fn the_menu_reads_only_the_shown_poses_and_none_of_the_move_code() {
    let id = "exact_menu_probe";
    install(
        id,
        &[
            (0, 0, Some(90)),
            (0, 1, Some(90)),
            (0, 2, Some(90)),
            (0, 3, Some(90)),
            (9000, 1, Some(200)),
        ],
    );
    let fighter = fighter(id);
    let menu = crate::compile_native_preview(&fighter, 1);
    let full = crate::compile_native(&fighter, 1, true);
    assert!(
        menu.states.is_empty()
            && menu.sounds.is_empty()
            && full.states.contains_key(&200)
            && !full.sounds.is_empty()
    );
    assert_eq!(menu.anims.len(), 2);
    for key in ["data.life", "data.attack", "velocity.walk.fwd.x"] {
        assert_eq!(
            menu.c(key, 0.0),
            full.c(key, 0.0),
            "{key} written after the states still counts"
        );
    }
    for key in [(0, 0), (0, 1), (0, 2)] {
        assert_eq!(
            menu.indexed[&key].pixels.read(),
            full.indexed[&key].pixels.read(),
            "{key:?}"
        );
    }
    assert!(
        !menu.indexed.contains_key(&(0, 3)),
        "the attack stays packed"
    );
    assert_eq!(menu.win_quote, "Done.");
}

#[test]
fn a_converted_fighter_shows_its_own_face_or_else_the_first_pose_it_has() {
    let with_face = fighter("exact_face_probe");
    install(
        "exact_face_probe",
        &[(0, 0, Some(90)), (9000, 0, Some(60)), (9000, 1, Some(200))],
    );
    assert_eq!(
        colour(&crate::select_portrait(&with_face, 1).unwrap()),
        [200, 200, 200, 255]
    );

    let faceless = fighter("exact_pose_probe");
    install("exact_pose_probe", &[(0, 0, None), (0, 1, Some(90))]);
    assert_eq!(
        colour(&crate::select_portrait(&faceless, 1).unwrap()),
        [255, 0, 0, 255],
        "an old SFF draws its body with the .act palette"
    );

    let unpacked = fighter("exact_unpacked_probe");
    assert!(
        thumbnail(&unpacked, unpacked.mugen.as_ref().unwrap(), 1).is_none(),
        "no picture before the pack arrives"
    );
}
