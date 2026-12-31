use crate::support::*;
use ume_engine::matchs::Match;

const PUNCH: &str = "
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
damage = 40
animtype = Hard
hitflag = MAF
pausetime = 8, 8
ground.type = Low
ground.velocity = -4
ground.hittime = 12
";

const HORDE: &str = "
[Statedef 0]
type = S
physics = S
anim = 0
[State 0, summon]
type = Helper
trigger1 = NumHelper = 0 && Var(5) = 0
id = 1000
stateno = 1010
pos = -40, 0
[State 0, summoned]
type = VarSet
trigger1 = 1
v = 5
value = 1
[State 0, toll]
type = VarAdd
trigger1 = NumHelper(1000) && Helper(1000), GetHitVar(damage)
v = 6
value = Helper(1000), GetHitVar(damage)
[Statedef 1010]
type = S
movetype = I
physics = N
anim = 0
[State 1010, override]
type = HitOverride
trigger1 = 1
attr = SCA, AA, AT, AP
stateno = 1050
[Statedef 1050]
type = S
movetype = H
physics = N
anim = 0
[State 1050, wound]
type = LifeAdd
trigger1 = Time >= 0
value = -GetHitVar(damage)
[State 1050, kind]
type = VarSet
trigger1 = Time = 0
v = 1
value = GetHitVar(animtype) * 10 + GetHitVar(groundtype)
[State 1050, end]
type = ChangeState
trigger1 = HitOver
value = 1060
[Statedef 1060]
type = S
physics = N
anim = 0
";

fn struck_minion() -> Match {
    let mut m = duel(mugen_char("puncher", PUNCH), mugen_char("horde", HORDE));
    face_off(&mut m, 200.0);
    ticks(&mut m, 2);
    let minion = m
        .fighters
        .iter()
        .position(|f| f.is_helper)
        .expect("a minion");
    m.fighters[minion].pos.x = m.fighters[0].pos.x + 40.0;
    enter(&mut m, 0, 200);
    m
}

#[test]
fn a_minion_that_takes_its_own_damage_from_the_hit_loses_it_once() {
    let mut m = struck_minion();
    ticks(&mut m, 40);
    let minion = m
        .fighters
        .iter()
        .find(|f| f.is_helper)
        .expect("the minion is still there");
    assert_eq!(minion.life, minion.life_max - 40.0);
    assert_eq!(
        minion.vars[1], 22,
        "animtype hard and ground type low reach the script"
    );
    assert_eq!(minion.state_no, 1060, "the stun of the hit ends");
}

#[test]
fn an_owner_that_reads_the_wound_of_its_minion_pays_it_once() {
    let mut m = struck_minion();
    ticks(&mut m, 40);
    assert_eq!(m.fighters[1].vars[6], 40);
}
