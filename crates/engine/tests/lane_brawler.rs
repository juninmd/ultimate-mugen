use crate::support;
use std::sync::Arc;
use support::*;
use ume_engine::chardef::CharDef;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::k;
use ume_engine::lane::ai_brawler_step;
use ume_engine::matchs::Match;

const STRIKE_CNS: &str = "
[Statedef 200]
type = S
movetype = A
physics = S
anim = 200
ctrl = 0

[State 200, hit]
type = HitDef
trigger1 = Time = 0
attr = S, NA
damage = 80, 10
hitflag = MAFD
guardflag = MA
pausetime = 0, 0
ground.velocity = -4
ground.hittime = 12
hitonce = 1

[State 200, end]
type = ChangeState
trigger1 = AnimTime = 0
value = 0
ctrl = 1
";

fn brawler_char(name: &str) -> Arc<CharDef> {
    let mut c = mugen_char(name, STRIKE_CNS);
    let def = Arc::get_mut(&mut c).expect("unique");
    def.commands = vec![
        ume_engine::commands::parse_command("holdfwd", "/$F", 1, 1),
        ume_engine::commands::parse_command("holdback", "/$B", 1, 1),
    ];
    def.anims.insert(
        20,
        anim(20, vec![frame(6, vec![], vec![[-16.0, -80.0, 16.0, 0.0]])]),
    );
    if let Some(a) = def.anims.get_mut(&200) {
        for fr in &mut a.frames {
            if !fr.clsn1.is_empty() {
                fr.clsn1 = vec![[0.0, -70.0, 95.0, -15.0]];
            }
        }
    }
    c
}

fn lane_match(foes: usize) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(brawler_char("hero"), 0, 0, 1);
    for i in 0..foes {
        m.add_player(brawler_char(&format!("foe{i}")), 1, 0, 2);
    }
    m.lanes.active = true;
    m.lanes.far = -30.0;
    m.lanes.near = 30.0;
    m.lanes.show_foe_hud = false;
    m.start_round();
    let zeros = vec![0u32; 1 + foes];
    while m.round_state != 2 {
        m.tick(&zeros);
    }
    for _ in 0..120 {
        if m.fighters.iter().all(|f| f.ctrl) {
            break;
        }
        m.tick(&zeros);
    }
    m
}

#[test]
fn hero_turns_freely_and_walks_forward_in_both_directions() {
    let mut m = lane_match(1);
    m.fighters[0].pos.x = 0.0;
    m.fighters[1].pos.x = 120.0;
    m.fighters[0].facing = 1.0;
    for _ in 0..8 {
        m.tick(&[k::L | k::PILOT, 0]);
    }
    assert_eq!(m.fighters[0].facing, -1.0);
    assert!(m.fighters[0].pos.x < -5.0);
    for _ in 0..12 {
        m.tick(&[k::R | k::PILOT, 0]);
    }
    assert_eq!(m.fighters[0].facing, 1.0);
}

#[test]
fn pure_vertical_lane_walk_plays_walk_animation_and_returns_to_idle() {
    let mut m = lane_match(1);
    let start_x = m.fighters[0].pos.x;
    for _ in 0..6 {
        m.tick(&[k::LANE_UP | k::MOTION, 0]);
    }
    assert_eq!(m.fighters[0].state_no, 0);
    assert_eq!(m.fighters[0].anim_no, 20);
    assert!((m.fighters[0].pos.x - start_x).abs() < 0.01);
    for _ in 0..20 {
        m.tick(&[0, 0]);
    }
    assert_eq!(m.fighters[0].state_no, 0);
    assert_eq!(m.fighters[0].anim_no, 0);
}

#[test]
fn single_strike_cleaves_multiple_foes_in_same_lane() {
    let mut m = lane_match(3);
    m.fighters[0].pos.x = 0.0;
    m.fighters[0].facing = 1.0;
    m.fighters[0].lane = 0.0;
    m.fighters[1].pos.x = 36.0;
    m.fighters[1].lane = 0.0;
    m.fighters[2].pos.x = 52.0;
    m.fighters[2].lane = 4.0;
    m.fighters[3].pos.x = 40.0;
    m.fighters[3].lane = 26.0;
    let l1 = m.fighters[1].life;
    let l2 = m.fighters[2].life;
    let l3 = m.fighters[3].life;
    enter(&mut m, 0, 200);
    for _ in 0..20 {
        m.tick(&[0, 0, 0, 0]);
    }
    assert!(m.fighters[1].life < l1, "first foe in lane is struck");
    assert!(
        m.fighters[2].life < l2,
        "second foe in lane is also cleaved"
    );
    assert_eq!(m.fighters[3].life, l3, "off-lane foe is untouched");
}

#[test]
fn launched_foe_bowls_over_ally_in_same_lane() {
    let mut m = lane_match(2);
    let hero_id = m.fighters[0].id;
    m.fighters[0].pos.x = -80.0;
    m.fighters[1].pos.x = 0.0;
    m.fighters[1].pos.y = -12.0;
    m.fighters[1].lane = 0.0;
    m.fighters[1].facing = -1.0;
    m.fighters[1].move_type = 'H';
    m.fighters[1].state_type = 'A';
    m.fighters[1].ghv.fall = true;
    m.fighters[1].vel.x = -6.0;
    m.fighters[1].last_hit_by = Some(hero_id);
    m.fighters[2].pos.x = 18.0;
    m.fighters[2].lane = 0.0;
    let start_life = m.fighters[2].life;
    m.tick(&[0, 0, 0]);
    assert!(m.fighters[2].life < start_life, "ally takes bowling damage");
    assert_eq!(m.fighters[2].move_type, 'H');
    assert_eq!(m.fighters[0].combo_count, 1);
}

#[test]
fn second_foe_flanks_opposite_side_and_waiting_foe_holds_back() {
    let mut m = lane_match(3);
    m.fighters[0].pos.x = 0.0;
    m.fighters[0].lane = 0.0;
    m.fighters[1].pos.x = 45.0;
    m.fighters[1].lane = 0.0;
    m.fighters[2].pos.x = 85.0;
    m.fighters[2].lane = 0.0;
    m.fighters[3].pos.x = 95.0;
    m.fighters[3].lane = 0.0;
    let flank = ai_brawler_step(&m, 2).expect("second foe flanks");
    assert_ne!(
        flank & k::L,
        0,
        "second foe moves left to flank opposite side"
    );
    let wait = ai_brawler_step(&m, 3).expect("third foe waits");
    assert_ne!(wait & k::R, 0, "waiting foe steps back to mid-range");
}

#[test]
fn scroll_preserves_hero_lane_and_jogs_foes_in() {
    let mut m = lane_match(1);
    m.stage.bound_left = -380.0;
    m.stage.bound_right = 120.0;
    m.stage.p1x = 430.0;
    m.stage.p2x = 570.0;
    m.lanes.target_x = 500.0;
    m.lanes.bound_span = 380.0;
    m.fighters[0].lane = -18.0;
    m.fighters[1].pos.x = 760.0;
    m.fighters[1].ctrl = false;
    let foe_start = m.fighters[1].pos.x;
    for _ in 0..120 {
        m.tick(&[0, 0]);
        if !m.is_lane_scrolling() {
            break;
        }
    }
    assert!(!m.is_lane_scrolling());
    assert!(
        (m.fighters[0].lane + 18.0).abs() < 0.01,
        "hero keeps chosen lane"
    );
    assert!(
        m.fighters[1].pos.x < foe_start,
        "waiting foe jogged in during scroll"
    );
    assert!(m.fighters[0].ctrl && m.fighters[1].ctrl);
}
