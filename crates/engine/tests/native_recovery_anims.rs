use crate::support::{duel, enter};
use serde_json::json;
use std::sync::Arc;
use ume_engine::matchs::Match;
use ume_native::{compile_native, NativeChar};

fn recovering_fighter() -> NativeChar {
    let hold = |pose: &str| json!({"frames": [{"pose": pose, "ticks": -1}]});
    let leave =
        |pose: &str| json!({"frames": [{"pose": pose, "ticks": 2}, {"pose": "idle0", "ticks": 2}]});
    let sway =
        json!({"frames": [{"pose": "dizzyL", "ticks": 10}, {"pose": "dizzyR", "ticks": 10}]});
    serde_json::from_value(json!({
        "format": "umf/2",
        "id": "recovery_lab",
        "name": "Recovery Lab",
        "series": "Lab",
        "author": "Lab",
        "color": "#8090a0",
        "art": {"type": "sprites"},
        "anims": {
            "idle": hold("idle0"), "crouch": hold("crouch"), "jumpUp": hold("jumpUp"), "hitLight": hold("hitLight"),
            "guard": hold("guard"), "crouchGuard": hold("crouchGuard"), "airGuard": hold("airGuard"),
            "guardEnd": leave("guardEndS"), "crouchGuardEnd": leave("crouchGuardEndS"), "airGuardEnd": leave("airGuardEndS"),
            "dizzy": sway
        },
        "moves": []
    }))
    .unwrap()
}

fn lab() -> Match {
    let def = Arc::new(compile_native(&recovering_fighter(), 1, false));
    duel(def.clone(), def)
}

fn anim_leaving_guard(stance: char) -> i32 {
    let mut m = lab();
    m.fighters[0].state_type = stance;
    if stance == 'A' {
        m.fighters[0].pos.y = -80.0;
    }
    enter(&mut m, 0, 140);
    m.tick(&[0, 0]);
    m.fighters[0].anim_real
}

#[test]
fn a_dizzy_fighter_sways_in_its_own_dizzy_animation() {
    let mut m = lab();
    enter(&mut m, 0, 5300);
    m.tick(&[0, 0]);
    assert_eq!(m.fighters[0].anim_real, 5300);
}

#[test]
fn leaving_guard_plays_the_animation_of_the_stance() {
    assert_eq!(['S', 'C', 'A'].map(anim_leaving_guard), [140, 141, 142]);
}

#[test]
fn a_fighter_leaving_crouch_guard_gets_control_back_when_the_animation_ends() {
    let mut m = lab();
    m.fighters[0].state_type = 'C';
    enter(&mut m, 0, 140);
    for _ in 0..8 {
        m.tick(&[0, 0]);
    }
    assert!(
        m.fighters[0].ctrl,
        "still locked in state {}",
        m.fighters[0].state_no
    );
}
