use crate::support;

use std::sync::Arc;
use support::mugen_char;
use ume_engine::chardef::{CharDef, FormInfo};
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::{Match, ARCADE_BOSS_BARS};

const RESCUER: usize = 0;
const BOSS: usize = 1;
const PUPPET: usize = 2;

fn shaper(name: &str) -> Arc<CharDef> {
    let mut def = Arc::into_inner(mugen_char(name, "")).unwrap();
    def.forms = [FormInfo {
        name: "Unsealed".into(),
        cost: 1000.0,
        attack: 1.3,
        defense: 1.25,
        target: None,
        target_form: 0,
        look: None,
    }]
    .into();
    Arc::new(def)
}

fn two_against_one() -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(shaper("rescuer"), 0, 0, 1);
    m.add_player(shaper("boss"), 1, 0, 2);
    m.add_player(shaper("puppet"), 1, 1, 4);
    m.final_boss = true;
    m.team_simul = true;
    m.possess(1, 0.6);
    m
}

fn open_round(m: &mut Match, round: i32) {
    m.round_no = round;
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0, 0]);
    }
}

#[test]
fn the_puppet_beside_the_boss_is_not_a_second_boss() {
    let mut m = two_against_one();
    let (boss, puppet) = (m.fighters[BOSS].life_max, m.fighters[PUPPET].life_max);
    m.open_every_round_in_form(1);
    m.grant_arcade_boss_life();
    for round in [1, 2] {
        open_round(&mut m, round);
        assert_eq!(
            (m.fighters[BOSS].form, m.fighters[PUPPET].form),
            (1, 0),
            "round {round}"
        );
        assert_eq!(
            (m.fighters[BOSS].life_bars, m.fighters[PUPPET].life_bars),
            (ARCADE_BOSS_BARS, 1)
        );
        assert!(m.fighters[BOSS].life >= boss * ARCADE_BOSS_BARS as f32);
        assert_eq!(m.fighters[PUPPET].life, puppet);
        assert_eq!(
            (m.fighters[BOSS].fury, m.fighters[PUPPET].fury),
            (round == 2, false)
        );
    }
}

#[test]
fn a_possessed_fighter_stays_marked_in_every_round_and_nobody_else_is() {
    let mut m = two_against_one();
    for round in [1, 2] {
        open_round(&mut m, round);
        assert!(!m.fighter_pal(PUPPET).is_identity(), "round {round}");
        assert!(m.fighter_pal(RESCUER).is_identity() && m.fighter_pal(BOSS).is_identity());
    }
}

#[test]
fn the_round_only_ends_when_the_boss_and_the_puppet_are_both_down() {
    for first in [BOSS, PUPPET] {
        let mut m = two_against_one();
        open_round(&mut m, 1);
        m.fighters[first].life = 0.0;
        for _ in 0..120 {
            m.tick(&[0, 0, 0]);
        }
        assert_eq!(m.round_state, 2, "one of the two is still standing");
        m.fighters[BOSS + PUPPET - first].life = 0.0;
        for _ in 0..240 {
            m.tick(&[0, 0, 0]);
        }
        assert_ne!(m.round_state, 2);
    }
}
