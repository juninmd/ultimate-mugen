use serde_json::json;
use std::sync::Arc;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_native::{compile_native, parse_char};

const TAP: usize = 3;

fn played(input: &str, keys: &[u32]) -> Option<String> {
    let kit = json!({
        "format": "umf/2", "id": "stick", "name": "Stick", "series": "", "author": "", "color": "#fff", "art": { "type": "rig" },
        "anims": { "idle": { "frames": [{ "pose": "a", "ticks": 5 }] }, "cut": { "frames": [{ "pose": "a", "ticks": 9 }] } },
        "moves": [
            { "id": "motion", "name": "Motion", "input": input, "kind": "special", "anim": "cut" },
            { "id": "poke", "name": "Poke", "input": "x", "kind": "normal", "anim": "cut" }
        ]
    });
    let def = Arc::new(compile_native(
        &parse_char(&kit.to_string()).unwrap(),
        1,
        false,
    ));
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(def.clone(), 0, 0, 1);
    m.add_player(def.clone(), 1, 0, 2);
    m.start_round();
    while m.round_state != 2 || !m.fighters[0].ctrl {
        m.tick(&[0, 0]);
    }
    let last = *keys.last().unwrap();
    for bits in keys
        .iter()
        .flat_map(|&bits| [bits; TAP])
        .chain([last | k::X; TAP])
    {
        m.tick(&[bits, 0]);
        if let Some(mv) = def
            .movelist
            .iter()
            .find(|mv| mv.state == m.fighters[0].state_no)
        {
            return Some(mv.name.clone());
        }
    }
    None
}

#[test]
fn a_motion_that_ends_on_down_comes_out_with_the_stick_still_held() {
    let motion = Some("Motion".to_string());
    assert_eq!(played("~B, D, DB, x", &[k::L, k::D, k::D | k::L]), motion);
    assert_eq!(played("~F, D, DF, x", &[k::R, k::D, k::D | k::R]), motion);
    assert_eq!(played("~D, D, x", &[k::D, 0, k::D]), motion);
}

#[test]
fn a_standing_move_with_no_low_motion_stays_out_of_a_crouch() {
    assert_eq!(
        played("~D, DF, F, x", &[k::D, k::D | k::R, k::R, k::D]),
        None
    );
    assert_eq!(played("D, x", &[k::D, k::D, k::D]), None);
}
