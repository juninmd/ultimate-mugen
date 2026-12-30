//! Escape Burst (x+a+b, 500 meter) must break out of hitstun while airborne and crouching.
use crate::support::*;
use std::sync::{Arc, OnceLock};
use ume_engine::chardef::CharDef;
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_native::{compile_native, NativeChar};

fn burst_def() -> Arc<CharDef> {
    static DEF: OnceLock<Arc<CharDef>> = OnceLock::new();
    DEF.get_or_init(|| {
        let raw = serde_json::json!({
            "format": "umf/2",
            "art": {"type": "sprites"},
            "anims": {"idle": {"frames": [{"ticks": 10}]}},
            "id": "burst_tester",
            "name": "Burst Tester",
            "series": "test",
            "author": "test",
            "color": "#808080",
            "moves": [{
                "id": "escape_burst",
                "name": "Escape Burst",
                "input": "x+a+b",
                "kind": "special",
                "when": "stand",
                "anim": "idle",
                "cost": 500,
                "burst": true,
                "invuln": [1, 4]
            }]
        });
        let nc: NativeChar = serde_json::from_value(raw).expect("minimal native char");
        Arc::new(compile_native(&nc, 1, false))
    })
    .clone()
}

const BURST_COST: f32 = 500.0;
const ESCAPE_INPUT: u32 = k::X | k::A | k::B;

fn burst_state() -> i32 {
    burst_def()
        .movelist
        .iter()
        .find(|m| m.command == "m_escape_burst")
        .expect("kaito lists Escape Burst")
        .state
}

fn duel_ready() -> Match {
    let mut m = duel(burst_def(), mugen_char("dummy", ""));
    face_off(&mut m, 70.0);
    enter(&mut m, 0, 0);
    ticks(&mut m, 2);
    m.fighters[0].power = BURST_COST;
    m
}

fn hitstun_duel(state_type: char, state_no: i32) -> Match {
    let mut m = duel_ready();
    {
        let f = &mut m.fighters[0];
        f.state_no = state_no;
        f.state_type = state_type;
        f.move_type = 'H';
        f.ctrl = false;
        f.pos.y = if state_type == 'A' {
            f.ground_level - 40.0
        } else {
            f.ground_level
        };
    }
    m
}

fn invulnerable(m: &Match) -> bool {
    m.fighters[0]
        .not_hit_by
        .iter()
        .flatten()
        .any(|(attr, time)| *time > 0 && attr.contains("SCA"))
}

fn hold(m: &mut Match, bits: u32, count: usize) {
    for _ in 0..count {
        m.tick(&[bits, 0]);
    }
}

#[test]
fn an_airborne_hit_bursts_out_and_spends_the_meter() {
    let mut m = hitstun_duel('A', 5030);
    hold(&mut m, ESCAPE_INPUT, 1);
    let f = &m.fighters[0];
    assert_eq!(
        f.state_no,
        burst_state(),
        "air hitstun enters the burst state"
    );
    assert!(f.power < 1.0, "burst spends the 500 meter, got {}", f.power);
    assert!(
        invulnerable(&m),
        "burst grants NotHitBy SCA invulnerability"
    );
}

#[test]
fn a_crouching_hit_bursts_out_even_holding_down() {
    let mut m = hitstun_duel('C', 5010);
    hold(&mut m, ESCAPE_INPUT | k::D, 1);
    let f = &m.fighters[0];
    assert_eq!(
        f.state_no,
        burst_state(),
        "crouch hitstun with down held enters the burst state"
    );
    assert!(f.power < 1.0, "burst spends the 500 meter, got {}", f.power);
    assert!(
        invulnerable(&m),
        "burst grants NotHitBy SCA invulnerability"
    );
}

#[test]
fn the_burst_still_works_while_standing_with_control() {
    let mut m = duel_ready();
    m.fighters[0].state_type = 'S';
    m.fighters[0].move_type = 'I';
    m.fighters[0].ctrl = true;
    hold(&mut m, ESCAPE_INPUT, 1);
    assert_eq!(m.fighters[0].state_no, burst_state());
    assert!(
        m.fighters[0].power < 1.0,
        "burst spends the 500 meter, got {}",
        m.fighters[0].power
    );
}

#[test]
fn the_burst_cannot_break_knockdown_or_own_attacks() {
    let mut down = hitstun_duel('L', 5100);
    hold(&mut down, ESCAPE_INPUT, 1);
    assert_ne!(
        down.fighters[0].state_no,
        burst_state(),
        "knockdown range stays gated"
    );
    assert!(
        down.fighters[0].power > BURST_COST - 0.01,
        "knockdown does not spend meter"
    );

    let mut attacking = duel_ready();
    {
        let f = &mut attacking.fighters[0];
        f.state_type = 'S';
        f.move_type = 'A';
        f.ctrl = false;
    }
    hold(&mut attacking, ESCAPE_INPUT, 1);
    assert_ne!(
        attacking.fighters[0].state_no,
        burst_state(),
        "an own move is not cancelled by burst"
    );
    assert!(
        attacking.fighters[0].power > BURST_COST - 0.01,
        "own move does not spend meter"
    );
}

#[test]
fn the_escape_entry_never_fires_without_the_meter() {
    let mut m = hitstun_duel('A', 5040);
    m.fighters[0].power = BURST_COST - 1.0;
    let before = m.fighters[0].state_no;
    hold(&mut m, ESCAPE_INPUT, 1);
    assert_ne!(
        m.fighters[0].state_no,
        burst_state(),
        "insufficient meter never enters burst"
    );
    assert_eq!(
        m.fighters[0].state_no, before,
        "insufficient meter leaves the hit state in place"
    );
}
