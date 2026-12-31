use super::{Pilot, Session};
use crate::stages::{Stage, StageArt, StageKind};
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;
use ume_engine::loader::load_mugen_char;
use ume_engine::matchs::StageInfo;
use ume_formats::vfs::{add_zip, find_char_defs, Vfs};

fn kfm() -> Arc<CharDef> {
    Arc::new(kfm_def())
}

pub(super) fn kfm_def() -> CharDef {
    let zip_path = format!("{}/assets/mugen/elecbyte.zip", env!("CARGO_MANIFEST_DIR"));
    let mut vfs = Vfs::new();
    add_zip(&mut vfs, &std::fs::read(zip_path).unwrap(), "").unwrap();
    let def = find_char_defs(&vfs).into_iter().next().unwrap();
    load_mugen_char(&vfs, &def, 1, false).unwrap()
}

pub(super) fn flat_stage() -> Stage {
    Stage {
        id: "",
        info: StageInfo {
            bound_left: -2000.0,
            bound_right: 2000.0,
            p1x: -100.0,
            p2x: 100.0,
            ..Default::default()
        },
        art: StageArt::Procedural {
            back: vec![],
            particles: vec![],
            tint: None,
        },
        music: 0,
        kind: StageKind::Custom,
        bgm: None,
    }
}

fn arena_session() -> Session {
    let hero = kfm();
    let teams = [vec![hero.clone(), hero.clone()], vec![hero; 100]];
    let mut pilots = vec![Pilot::Human(0)];
    for k in 0..100 {
        pilots.push(Pilot::Cpu(Ai::new(4, 99 + k as u32)));
        if k == 0 {
            pilots.push(Pilot::Cpu(Ai::new(4, 7)));
        }
    }
    let mut sess = Session::new(
        teams,
        flat_stage(),
        pilots,
        false,
        false,
        true,
        false,
        false,
        [1.0, 1.0],
    );
    sess.m.enable_power_arena();
    sess.m.enable_swarm(100);
    sess
}

#[test]
fn tab_switches_the_human_between_squad_members_in_a_hundred_fighter_arena() {
    let mut sess = arena_session();
    let roots = sess.m.root_indices();
    let (hero, mate) = (sess.m.fighters[roots[0]].id, sess.m.fighters[roots[2]].id);
    assert_eq!(sess.human_ids(), vec![hero]);
    sess.switch_control();
    assert_eq!(
        sess.human_ids(),
        vec![mate],
        "TAB hands the human to the next teammate"
    );
    assert!(matches!(sess.pilots[0], Pilot::Cpu(_)));
    assert!(matches!(sess.pilots[2], Pilot::Human(0)));
    assert!(sess.cpu_ids().contains(&hero));
    sess.switch_control();
    assert_eq!(
        sess.human_ids(),
        vec![hero],
        "TAB cycles back to the first fighter"
    );
}

#[test]
fn a_dead_human_switches_to_the_next_living_teammate() {
    let mut sess = arena_session();
    let roots = sess.m.root_indices();
    let hero = sess.m.fighters[roots[0]].id;
    sess.m.fighters[roots[0]].life = 0.0;
    sess.m.fighters[roots[0]].alive = false;
    sess.switch_control();
    assert_ne!(sess.human_ids(), vec![hero]);
    assert_eq!(sess.human_ids().len(), 1);
}
