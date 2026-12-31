use crate::support::*;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::input::k;
use ume_engine::matchs::Match;
use ume_engine::taunt::{own_taunt, ENGINE_STATE_TAUNT};

const ROUTE: &str = "\
[Statedef 197]
type = S
ctrl = 0
anim = 195

[State 197, end]
type = ChangeState
trigger1 = Time = 12
value = 0
ctrl = 1

[Statedef -1]
[State -1, Taunt]
type = ChangeState
value = 197
trigger1 = command = \"start\"
";
const OTHER_USE_OF_195: &str = "[Statedef 195]\ntype = S\nctrl = 0\nanim = 0\n";

fn teaser(cns: &str, poses: &[i32], pose_ticks: i32) -> Arc<CharDef> {
    let mut d = Arc::try_unwrap(mugen_char("teaser", cns)).ok().unwrap();
    for &no in poses {
        d.anims
            .insert(no, anim(no, vec![frame(pose_ticks, vec![], vec![HURT])]));
    }
    Arc::new(d)
}

fn fight(def: Arc<CharDef>) -> Match {
    let mut m = duel(def, mugen_char("rival", ""));
    while m.round_state != 2 || !m.fighters[0].ctrl {
        m.tick(&[0, 0]);
    }
    m
}

fn taunted(def: Arc<CharDef>) -> (i32, i32) {
    let mut m = fight(def);
    m.tick(&[k::TAUNT, 0]);
    let shown = (m.fighters[0].state_no, m.fighters[0].anim_no);
    ticks(&mut m, 200);
    assert!(
        m.fighters[0].ctrl && m.fighters[0].state_no == 0,
        "the taunt never gave control back"
    );
    shown
}

#[test]
fn the_button_plays_the_taunt_the_author_wrote() {
    assert_eq!(taunted(teaser(ROUTE, &[195], 30)), (197, 195));
}

#[test]
fn a_fighter_without_a_taunt_strikes_the_best_pose_it_has() {
    assert_eq!(
        taunted(teaser("", &[180, 195], 30)),
        (ENGINE_STATE_TAUNT, 195)
    );
    assert_eq!(
        taunted(teaser("", &[180, 181], -1)),
        (ENGINE_STATE_TAUNT, 181)
    );
}

#[test]
fn an_unrelated_state_195_is_not_taken_for_a_taunt() {
    let def = teaser(OTHER_USE_OF_195, &[195], 30);
    assert_eq!(own_taunt(&def), None);
    assert_eq!(taunted(def), (ENGINE_STATE_TAUNT, 195));
}

#[test]
fn a_pose_of_one_quick_drawing_is_still_seen() {
    let mut m = fight(teaser("", &[195], 1));
    m.tick(&[k::TAUNT, 0]);
    ticks(&mut m, 15);
    assert_eq!(m.fighters[0].state_no, ENGINE_STATE_TAUNT);
}

#[test]
fn holding_the_button_taunts_once_and_a_busy_fighter_never_does() {
    let mut m = fight(teaser(ROUTE, &[195], 30));
    for _ in 0..60 {
        m.tick(&[k::TAUNT, 0]);
    }
    assert_eq!(
        m.fighters[0].state_no, 0,
        "a held button must not loop the taunt"
    );
    m.tick(&[0, 0]);
    m.fighters[0].ctrl = false;
    m.tick(&[k::TAUNT, 0]);
    assert_eq!(m.fighters[0].state_no, 0);
}

#[test]
fn a_fighter_with_no_pose_at_all_ignores_the_button() {
    assert_eq!(taunted(teaser("", &[], 0)), (0, 0));
}
