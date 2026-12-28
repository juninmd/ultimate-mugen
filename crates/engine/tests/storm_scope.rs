use crate::storm_form::{duel, run, strike, VILLAIN};
use ume_engine::matchs::{GrudgeRule, Rite};

#[test]
fn a_nemesis_leaves_his_learned_techniques_outside_the_storm() {
    let mut m = duel();
    m.bear_grudge(VILLAIN, GrudgeRule::new(0, 5));
    m.start_round();
    assert!(m.enable_ordeal(Rite::Tempest) && m.grudge.is_none());
    assert_eq!(m.fighters[VILLAIN].life, m.fighters[VILLAIN].life_max);
}

#[test]
fn a_final_boss_in_the_power_arena_stays_mortal_to_skills_without_the_storm() {
    let mut m = duel();
    m.final_boss = true;
    m.start_round();
    m.enable_power_arena();
    assert!(run(&mut m, 900).is_empty() && m.ordeal.is_none());
    assert!(strike(&mut m, "SA", false) > 0.0);
}
