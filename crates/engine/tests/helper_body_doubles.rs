use crate::support::*;
use ume_engine::matchs::Match;

const DOUBLE: &str = "
[Statedef 600]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 600, body double]
type = Helper
trigger1 = Time = 0
id = 1
stateno = 610
pos = 0, 0

[Statedef 610]
type = S
movetype = I
physics = N
anim = 0

[State 610, protected]
type = NotHitBy
trigger1 = 1
value = SCA

[State 610, end]
type = DestroySelf
trigger1 = Time = 20

[Statedef 620]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 620, redirected]
type = HitOverride
trigger1 = 1
attr = SCA, AA, AP, AT
stateno = 630

[Statedef 630]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[Statedef 650]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 650, unprotected arrow]
type = Helper
trigger1 = Time = 0
id = 1
stateno = 660
pos = 0, 0

[Statedef 660]
type = A
movetype = A
physics = N
anim = 1000

[Statedef 640]
type = S
movetype = I
physics = N
anim = 0
ctrl = 0

[State 640, protected]
type = NotHitBy
trigger1 = Time < 3
value = SCA
";

const ATTACKER: &str = "
[Statedef 700]
type = S
movetype = A
physics = N
anim = 300
ctrl = 0

[State 700, strike every tick]
type = HitDef
trigger1 = 1
attr = S, NA
damage = 1
hitflag = MAFD
pausetime = 0, 0
ground.velocity = 0
ground.hittime = 5

[Statedef 710]
type = S
movetype = A
physics = N
anim = 0
ctrl = 0

[State 710, shot]
type = Projectile
trigger1 = Time = 0
projanim = 1000
projid = 1
offset = 60, -30
velocity = 0, 0
projremovetime = 30
attr = S, NP
damage = 1
hitflag = MAFD
pausetime = 0, 0
";

fn fight(attack: i32, defense: i32) -> Match {
    let mut m = duel(
        mugen_char("attacker", ATTACKER),
        mugen_char("defender", DOUBLE),
    );
    face_off(&mut m, 60.0);
    enter(&mut m, 0, attack);
    ticks(&mut m, 3);
    enter(&mut m, 1, defense);
    m
}

#[test]
fn a_protected_body_double_never_turns_into_a_second_fighter() {
    let mut m = duel(
        mugen_char("attacker", ATTACKER),
        mugen_char("defender", DOUBLE),
    );
    face_off(&mut m, 60.0);
    enter(&mut m, 1, 600);
    enter(&mut m, 0, 700);
    let mut seen = 0;
    for _ in 0..60 {
        m.tick(&[0, 0]);
        for helper in m.fighters.iter().filter(|f| f.is_helper) {
            seen += 1;
            assert_eq!((helper.state_no, helper.move_type), (610, 'I'));
        }
    }
    assert!(
        m.fighters[1].received_hits > 0,
        "the attack never reached the defender"
    );
    assert!(seen > 10, "the double never showed up");
    assert_eq!(m.fighters.len(), 2, "the double outlived its own state");
}

#[test]
fn a_one_tick_filter_protects_during_the_tick_that_sets_it() {
    let mut m = fight(700, 640);
    let before = m.fighters[1].received_hits;
    ticks(&mut m, 3);
    assert_eq!(m.fighters[1].received_hits, before);
    ticks(&mut m, 2);
    assert!(
        m.fighters[1].received_hits > before,
        "the filter must end with its time"
    );
}

#[test]
fn a_one_tick_override_also_answers_projectiles() {
    let mut m = duel(
        mugen_char("attacker", ATTACKER),
        mugen_char("defender", DOUBLE),
    );
    face_off(&mut m, 60.0);
    enter(&mut m, 1, 620);
    enter(&mut m, 0, 710);
    ticks(&mut m, 5);
    assert_eq!(m.fighters[1].state_no, 630);
}

#[test]
fn an_effect_helper_knocked_out_of_its_script_leaves_the_fight() {
    let mut m = duel(
        mugen_char("attacker", ATTACKER),
        mugen_char("defender", DOUBLE),
    );
    face_off(&mut m, 60.0);
    enter(&mut m, 1, 650);
    ticks(&mut m, 2);
    assert_eq!(m.fighters.len(), 3);
    let hit = ume_engine::fighter::HitDefData {
        damage: 1.0,
        hitflag: "MAFD".into(),
        ground_hit_time: 5,
        air_hit_time: 5,
        yaccel: 0.35,
        air_vel: [-1.0, -3.0],
        p1stateno: -1,
        p2stateno: -1,
        ..Default::default()
    };
    m.apply_hit(0, 2, &hit, (0.0, 0.0), None);
    assert_eq!(m.fighters[2].move_type, 'H');
    ticks(&mut m, 240);
    assert_eq!(
        m.fighters.len(),
        2,
        "the arrow stayed as a copy of its owner"
    );
}

#[test]
fn a_helper_that_was_never_hit_keeps_its_neutral_state() {
    let mut m = duel(
        mugen_char("attacker", ATTACKER),
        mugen_char("defender", DOUBLE),
    );
    enter(&mut m, 1, 650);
    ticks(&mut m, 2);
    enter(&mut m, 2, 0);
    ticks(&mut m, 240);
    assert_eq!(m.fighters.len(), 3);
}
