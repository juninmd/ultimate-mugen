use crate::support::fighters::compiled as load_native;
use ume_engine::ai::Ai;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::input::InputSource;
use ume_engine::matchs::Match;

#[test]
fn oboro_transforms_into_next_form_when_defeated_at_least_once() {
    let kaito = load_native("kaito");
    let oboro = load_native("oboro");
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(kaito, 0, 0, 1);
    m.add_player(oboro, 1, 0, 1);
    m.wins = [1, 0];
    m.round_no = 2;
    m.start_round();
    for _ in 0..320 {
        m.tick(&[0, 0]);
        if m.round_state == 2 {
            break;
        }
    }
    assert_eq!(m.round_state, 2);
    assert_eq!(m.fighters[1].form, 0);
    for _ in 0..60 { m.tick(&[0, 0]); }
    let boss = &m.fighters[1];
    assert_eq!(boss.form, 1);
    assert_eq!(boss.active_form_name(), "Véu Desperto");
    assert!(boss.attack_mul > 1.3);
    let declared = boss.base_def.forms[0].defense;
    assert!(declared > 1.0 && (boss.defence_mul - declared).abs() < 1e-3, "tougher by what the pack declares");
}

#[test]
fn awaken_boss_phase_starts_oboro_in_primordial_form_with_boosted_stats_and_ai() {
    let suzume = load_native("suzume");
    let oboro = load_native("oboro");
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(suzume, 0, 0, 1);
    m.add_player(oboro, 1, 0, 1);
    let base_life = m.fighters[1].life_max;
    m.awaken_boss_phase(3);
    let boss = &m.fighters[1];
    assert_eq!(boss.form, 3);
    assert_eq!(boss.active_form_name(), "Eclipse Primordial");
    assert!(boss.life_max > base_life * 1.25);
    assert_eq!(boss.power, boss.power_max);
    m.start_round();
    for _ in 0..320 {
        m.tick(&[0, 0]);
        if m.round_state == 2 {
            break;
        }
    }
    assert_eq!(m.fighters[1].form, 0);
    m.awaken_boss_phase(3);
    let mut ai_p1 = Ai::new(6, 11);
    let mut ai_boss = Ai::new(8, 99);
    for _ in 0..360 {
        let b0 = ai_p1.poll(&m, 0);
        let b1 = ai_boss.poll(&m, 1);
        m.tick(&[b0, b1]);
    }
    assert_eq!(m.fighters[1].form, 3);
    assert!(m.fighters[1].alive);
}

#[test]
fn a_final_boss_phase_keeps_its_form_in_every_round() {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(load_native("suzume"), 0, 0, 1);
    m.add_player(load_native("oboro"), 1, 0, 1);
    m.open_every_round_in_form(3);
    let (life, attack) = (m.fighters[1].life_max, m.fighters[1].attack_mul);
    for (round, wins) in [(1, [0, 0]), (2, [0, 1]), (3, [1, 1])] {
        m.round_no = round;
        m.wins = wins;
        m.start_round();
        let boss = &m.fighters[1];
        assert_eq!(boss.form, 3, "round {round} opened without the transformation");
        assert_eq!((boss.life_max, boss.life), (life, life));
        assert!((boss.attack_mul - attack).abs() < 0.001, "round {round} stacked the attack bonus");
        assert_eq!(m.fighters[0].form, 0);
    }
}
