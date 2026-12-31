use crate::support::*;
use std::sync::Arc;
use ume_engine::fighter::HitDefData;
use ume_engine::matchs::Match;

const KO_GROUND_CHAR: &str = "
[Statedef 0]
type = S
physics = S
ctrl = 1

[Statedef 5900]
type = S

[Statedef 5150]
type = L
movetype = H
physics = N
anim = 5000
";

fn wait_round(m: &mut Match, round: i32) {
    for _ in 0..3000 {
        m.tick(&[0, 0]);
        if m.round_no == round && m.round_state == 0 {
            return;
        }
    }
    panic!("round {round} never started");
}

fn wait_fight(m: &mut Match) {
    for _ in 0..1000 {
        m.tick(&[0, 0]);
        if m.round_state == 2 {
            return;
        }
    }
    panic!("fight never started");
}

#[test]
fn round_two_restores_spawn_pose_animation_and_clears_combat_leftovers() {
    let a = mugen_char("a", KO_GROUND_CHAR);
    let b = mugen_char("b", KO_GROUND_CHAR);
    let mut m = duel(a, b);
    let roots = m.root_indices();
    let spawn = [m.fighters[roots[0]].pos, m.fighters[roots[1]].pos];
    let faces = [m.fighters[roots[0]].facing, m.fighters[roots[1]].facing];
    m.fighters[roots[0]].vars[0] = 17;
    m.fighters[roots[0]].fvars[0] = 3.5;
    m.fighters[roots[1]].pos = ume_engine::fighter::V2 { x: 190.0, y: -40.0 };
    m.fighters[roots[1]].facing = 1.0;
    m.fighters[roots[1]].vel = ume_engine::fighter::V2 { x: 4.0, y: -3.0 };
    m.fighters[roots[1]].life = 0.0;
    m.fighters[roots[1]].alive = false;
    m.fighters[roots[1]].angle = 35.0;
    m.fighters[roots[1]].unhittable = 50;
    let death = m.fighters[roots[1]].def.clone();
    m.change_state(roots[1], 5150, death);
    assert_eq!(m.fighters[roots[1]].state_no, 5150);

    wait_round(&mut m, 2);
    for (k, &i) in roots.iter().enumerate() {
        let f = &m.fighters[i];
        assert_eq!(f.pos, spawn[k], "round 2 spawn position");
        assert_eq!(f.facing, faces[k], "round 2 facing");
        assert_eq!(f.vel, ume_engine::fighter::V2::default());
        assert_eq!(f.anim_real, 0, "round 2 starts in the idle animation");
        assert!(Arc::ptr_eq(&f.anim_def, &f.def), "round 2 uses own sprites");
        assert_eq!(f.angle, 0.0);
        assert_eq!(f.unhittable, 0);
        assert_eq!(f.vars[0], 0, "round variables reset");
        assert_eq!(f.fvars[0], 0.0, "round float variables reset");
    }
    wait_fight(&mut m);
    for &i in &roots {
        let f = &m.fighters[i];
        assert_eq!(f.state_no, 0, "round 2 leaves the round-start state");
        assert_eq!(f.anim_real, 0);
        assert!(f.alive && f.life == f.life_max && f.ctrl);
    }
}

#[test]
fn round_reset_keeps_only_variables_above_the_persist_index() {
    let mut a = mugen_char("persist", "");
    Arc::get_mut(&mut a)
        .unwrap()
        .constants
        .insert("intpersistindex".into(), 30.0);
    Arc::get_mut(&mut a)
        .unwrap()
        .constants
        .insert("data.intpersistindex".into(), 30.0);
    Arc::get_mut(&mut a)
        .unwrap()
        .constants
        .insert("data.floatpersistindex".into(), 20.0);
    let b = mugen_char("b", "");
    let mut m = duel(a, b);
    let roots = m.root_indices();
    m.fighters[roots[0]].vars[0] = 17;
    m.fighters[roots[0]].vars[35] = 23;
    m.fighters[roots[0]].fvars[0] = 3.5;
    m.fighters[roots[0]].fvars[25] = 9.5;
    m.fighters[roots[1]].life = 0.0;
    wait_round(&mut m, 2);
    let f = &m.fighters[roots[0]];
    assert_eq!(f.vars[0], 0, "variables below IntPersistIndex reset");
    assert_eq!(f.vars[35], 23, "variables above IntPersistIndex persist");
    assert_eq!(
        f.fvars[0], 0.0,
        "float variables below FloatPersistIndex reset"
    );
    assert_eq!(
        f.fvars[25], 9.5,
        "float variables above FloatPersistIndex persist"
    );
}

const ATTACKER_CNS: &str = "
[Statedef 200]
type = S
movetype = A
physics = S
anim = 200

[State 200, hit]
type = HitDef
trigger1 = Time = 0
attr = S, NA
hitflag = MAF
guardflag = MAF
damage = 10
p2stateno = 900
p2getp1state = 1

[Statedef 900]
type = S
movetype = H
physics = S

[State 900, custom_anim]
type = ChangeAnim2
trigger1 = Time = 0
value = 1000
";

const STUN_WITHOUT_ANIM: &str = "
[Statedef 5300]
type = S
movetype = H
physics = S
ctrl = 0
";

fn basic_hit() -> HitDefData {
    HitDefData {
        damage: 10.0,
        hitflag: "MAF".into(),
        guardflag: "MAF".into(),
        attr_state: "S".into(),
        attr_kind: vec!["NA".into()],
        airjuggle: 15,
        p2stateno: -1,
        p2getp1state: true,
        ..Default::default()
    }
}

#[test]
fn stun_restores_own_appearance_after_an_opponent_custom_animation() {
    let atk = mugen_char("atk", ATTACKER_CNS);
    let vic = mugen_char("vic", STUN_WITHOUT_ANIM);
    let mut m = duel(atk.clone(), vic.clone());
    face_off(&mut m, 55.0);
    let atk_idx = m
        .fighters
        .iter()
        .position(|f| Arc::ptr_eq(&f.def, &atk))
        .unwrap();
    let vic_idx = m
        .fighters
        .iter()
        .position(|f| Arc::ptr_eq(&f.def, &vic))
        .unwrap();
    m.fighters[vic_idx].ikemen.dizzy_max = 100.0;
    m.fighters[vic_idx].ikemen.dizzy_points = 5.0;
    let mut grab = basic_hit();
    grab.p2stateno = 900;
    m.apply_hit(atk_idx, vic_idx, &grab, (0.0, 0.0), None);
    m.tick(&[0, 0]);
    assert_eq!(m.fighters[vic_idx].state_no, 900);
    assert_eq!(m.fighters[vic_idx].anim_no, 1000);
    assert!(
        Arc::ptr_eq(&m.fighters[vic_idx].anim_def, &m.fighters[atk_idx].def),
        "victim is playing the attacker custom animation before stun"
    );

    let mut stun_hit = basic_hit();
    stun_hit.dizzy_points = 50.0;
    m.apply_hit(atk_idx, vic_idx, &stun_hit, (0.0, 0.0), None);
    let f = &m.fighters[vic_idx];
    assert_eq!(f.state_no, 5300);
    assert!(f.ikemen.dizzy, "dizzy state entered");
    assert!(
        Arc::ptr_eq(&f.anim_def, &f.def),
        "stunned fighter must render its own sprites, not the attacker's"
    );
    m.tick(&[0, 0]);
    let f = &m.fighters[vic_idx];
    assert!(Arc::ptr_eq(&f.anim_def, &f.def));
}
