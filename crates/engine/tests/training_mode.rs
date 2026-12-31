use std::sync::Arc;
use ume_engine::chardef::{CharDef, Param, StateDef};
use ume_engine::fighter::{HitDefData, V2};
use ume_engine::ikemen::TextItem;
use ume_engine::matchs::{Match, StageInfo};

fn state(id: i32, ty: &str, mv: &str, phys: &str) -> StateDef {
    StateDef {
        id,
        params: vec![
            ("type".into(), Param::new(ty)),
            ("movetype".into(), Param::new(mv)),
            ("physics".into(), Param::new(phys)),
        ],
        controllers: vec![],
    }
}

fn dummy() -> Arc<CharDef> {
    let mut cd = CharDef::empty("dummy");
    cd.local_w = 320.0;
    cd.local_h = 240.0;
    for s in [
        state(0, "S", "I", "S"),
        state(5000, "S", "H", "S"),
        state(5150, "L", "H", "N"),
    ] {
        cd.states.insert(s.id, s);
    }
    Arc::new(cd)
}

fn killing_hit() -> HitDefData {
    HitDefData {
        damage: 5000.0,
        kill: true,
        p2stateno: -1,
        hitflag: "MAF".into(),
        attr_state: "S".into(),
        attr_kind: vec!["NA".into()],
        airjuggle: 15,
        ..Default::default()
    }
}

#[test]
fn lethal_hit_never_kills_the_dummy_in_training() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let a = m.add_player(cd.clone(), 0, 0, 1);
    let b = m.add_player(cd, 1, 0, 2);
    m.training = true;
    m.round_state = 2;
    m.apply_hit(a, b, &killing_hit(), (0.0, 0.0), None);
    assert!(m.fighters[b].alive);
    assert!(m.fighters[b].life >= 1.0);
    for _ in 0..400 {
        m.tick(&[0, 0]);
    }
    assert!(m.fighters[b].alive);
    assert_ne!(m.fighters[b].state_no, 5150);
}

#[test]
fn dummy_already_stuck_in_the_dead_state_is_revived() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let _a = m.add_player(cd.clone(), 0, 0, 1);
    let b = m.add_player(cd.clone(), 1, 0, 2);
    m.training = true;
    m.round_state = 2;
    m.fighters[b].alive = false;
    m.fighters[b].life = 0.0;
    m.change_state(b, 5150, cd);
    m.tick(&[0, 0]);
    assert!(m.fighters[b].alive);
    assert_eq!(m.fighters[b].state_no, 0);
    assert_eq!(m.fighters[b].life, m.fighters[b].life_max);
}

#[test]
fn training_starts_with_full_meter() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let a = m.add_player(cd.clone(), 0, 0, 1);
    let b = m.add_player(cd.clone(), 1, 0, 2);
    m.training = true;
    m.start_round();
    assert_eq!(m.fighters[a].power, m.fighters[a].power_max);
    assert_eq!(m.fighters[b].power, m.fighters[b].power_max);
}

#[test]
fn training_meter_stays_spent_instead_of_refilling_every_tick() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let a = m.add_player(cd.clone(), 0, 0, 1);
    let b = m.add_player(cd.clone(), 1, 0, 2);
    m.training = true;
    m.round_state = 2;
    m.fighters[a].power = 120.0;
    m.fighters[b].power = 250.0;
    m.tick(&[0, 0]);
    assert_eq!(m.fighters[a].power, 120.0);
    assert_eq!(m.fighters[b].power, 250.0);
    assert!(m.fighters[a].power < m.fighters[a].power_max);
}

#[test]
fn normal_match_keeps_first_round_meter_empty() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let a = m.add_player(cd.clone(), 0, 0, 1);
    m.start_round();
    assert_eq!(m.fighters[a].power, 0.0);
}

#[test]
fn training_reset_centers_fighters_with_full_life_and_meter() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let a = m.add_player(cd.clone(), 0, 0, 1);
    let b = m.add_player(cd.clone(), 1, 0, 2);
    m.training = true;
    m.round_state = 2;
    let first = 5000;
    m.change_state(a, first, cd.clone());
    m.change_state(b, first, cd.clone());
    for (i, x) in [(a, -150.0), (b, 140.0)] {
        let f = &mut m.fighters[i];
        f.pos = V2 { x, y: -40.0 };
        f.vel = V2 { x: 3.0, y: -2.0 };
        f.life = 17.0;
        f.power = 120.0;
        f.ctrl = false;
        f.combo_count = 4;
        f.combo_damage = 33.0;
        f.received_hits = 5;
        f.received_damage = 44.0;
    }
    m.first_attack = Some(0);
    m.slow_mo = 12;
    m.texts.push(TextItem {
        owner: 0,
        id: -1,
        text: "HIT".into(),
        pos: V2::default(),
        vel: V2::default(),
        scale: [1.0, 1.0],
        color: [255, 255, 255],
        align: 0,
        time: 30,
    });
    m.training_reset();
    for (i, x, facing) in [(a, -70.0, 1.0), (b, 70.0, -1.0)] {
        let f = &m.fighters[i];
        assert_eq!(f.pos.x, x);
        assert_eq!(f.pos.y, 0.0);
        assert_eq!(f.vel.x, 0.0);
        assert_eq!(f.vel.y, 0.0);
        assert_eq!(f.facing, facing);
        assert_eq!(f.state_no, 0);
        assert_eq!(f.life, f.life_max);
        assert_eq!(f.power, f.power_max);
        assert!(f.ctrl && f.alive);
        assert_eq!(f.combo_count, 0);
        assert_eq!(f.received_hits, 0);
    }
    assert!(m.first_attack.is_none());
    assert_eq!(m.slow_mo, 0);
    assert!(m.texts.is_empty());
    m.tick(&[0, 0]);
    assert_eq!(m.fighters[a].pos.x, -70.0);
    assert_eq!(m.fighters[b].pos.x, 70.0);
}

#[test]
fn training_reset_does_nothing_outside_training() {
    let cd = dummy();
    let mut m = Match::new(cd.clone(), None, StageInfo::default());
    let a = m.add_player(cd.clone(), 0, 0, 1);
    let b = m.add_player(cd.clone(), 1, 0, 2);
    m.round_state = 2;
    m.fighters[a].pos.x = -150.0;
    m.fighters[a].life = 17.0;
    m.fighters[b].pos.x = 140.0;
    m.fighters[b].life = 23.0;
    m.training_reset();
    assert_eq!(m.fighters[a].pos.x, -150.0);
    assert_eq!(m.fighters[b].pos.x, 140.0);
    assert_eq!(m.fighters[a].life, 17.0);
    assert_eq!(m.fighters[b].life, 23.0);
}
