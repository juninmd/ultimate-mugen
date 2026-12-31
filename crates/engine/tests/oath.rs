use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::{Edge, Event, FateRule, Match, OATH_LIFE, OATH_SHIELD};

const HERO: usize = 0;
const BOSS: usize = 1;

fn last_battle(rule: FateRule) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("boss", ""), 1, 0, 2);
    m.final_boss = true;
    m.rounds_to_win = 1;
    m.seal_fate(rule);
    m.start_round();
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

fn fell(m: &mut Match, who: usize) {
    m.fighters[who].life = 0.0;
    m.fighters[who].alive = false;
    m.events.clear();
    m.tick(&[0, 0]);
}

fn answered(m: &Match) -> bool {
    m.events
        .iter()
        .any(|event| matches!(event, Event::Oath { .. }))
}

#[test]
fn each_oath_raises_the_hero_once_and_then_the_fall_is_real() {
    let mut m = last_battle(FateRule {
        oaths: 2,
        ..FateRule::default()
    });
    m.fighters[BOSS].pos.x = m.fighters[HERO].pos.x + 40.0;
    for left in [1, 0] {
        fell(&mut m, HERO);
        let hero = &m.fighters[HERO];
        assert!(answered(&m) && hero.alive && m.round_state == 2);
        assert!((hero.life - hero.life_max * OATH_LIFE).abs() < 1.0);
        assert!(hero.unhittable > OATH_SHIELD - 3);
        assert_eq!((m.oaths.left, m.oaths.kept), (left, 2 - left));
    }
    (0..20).for_each(|_| m.tick(&[0, 0]));
    assert!(
        m.fighters[BOSS].pos.x > m.fighters[HERO].pos.x + 40.0,
        "whoever was close is thrown back"
    );
    fell(&mut m, HERO);
    assert!(!answered(&m));
    assert_eq!((m.round_state, m.winner_side), (3, 1));
}

#[test]
fn an_oath_only_binds_in_the_final_battle_and_only_for_the_hero() {
    let mut ladder = last_battle(FateRule {
        oaths: 1,
        ..FateRule::default()
    });
    ladder.final_boss = false;
    fell(&mut ladder, HERO);
    assert_eq!((ladder.round_state, ladder.oaths.left), (3, 1));

    let mut boss = last_battle(FateRule {
        oaths: 1,
        ..FateRule::default()
    });
    fell(&mut boss, BOSS);
    assert_eq!(
        (boss.round_state, boss.winner_side, boss.oaths.left),
        (3, 0, 1)
    );
}

#[test]
fn a_climb_without_choices_leaves_a_hurt_fighter_as_it_was() {
    let mut m = last_battle(FateRule::default());
    m.fighters[HERO].life = 1.0;
    m.seal_fate(FateRule::default());
    assert_eq!(m.fighters[HERO].life, 1.0);
}

#[test]
fn each_choice_changes_only_the_fighter_it_is_about() {
    let plain = last_battle(FateRule::default());
    let hero = Edge {
        attack: 24,
        life: -25,
        guard: 0,
        charged: true,
    };
    let rival = Edge {
        attack: 0,
        life: 20,
        guard: -20,
        charged: false,
    };
    let m = last_battle(FateRule {
        hero,
        rival,
        ..FateRule::default()
    });
    let ratio = |who: usize, of: fn(&ume_engine::fighter::Fighter) -> f32| {
        of(&m.fighters[who]) / of(&plain.fighters[who])
    };
    assert!((ratio(HERO, |f| f.attack_mul) - 1.24).abs() < 0.001);
    assert!((ratio(HERO, |f| f.life_max) - 0.75).abs() < 0.001);
    assert!((ratio(BOSS, |f| f.life) - 1.2).abs() < 0.001);
    assert!((ratio(BOSS, |f| f.defence_mul) - 0.8).abs() < 0.001);
    assert!((ratio(BOSS, |f| f.attack_mul) - 1.0).abs() < 0.001);
}

#[test]
fn both_fighters_open_with_a_full_bar_when_the_rival_was_respected() {
    let charged = Edge {
        charged: true,
        ..Edge::default()
    };
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("rival", ""), 1, 0, 2);
    m.start_round();
    m.seal_fate(FateRule {
        hero: charged,
        rival: charged,
        ..FateRule::default()
    });
    assert!(m.fighters.iter().all(|f| f.power == f.power_max));
}

#[test]
fn the_nightmare_has_five_times_the_life_and_clock_of_the_fighter_it_copies() {
    let life = last_battle(FateRule::default()).fighters[BOSS].life_max;
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("hero", ""), 1, 0, 1);
    m.round_ticks = 600;
    m.seal_fate(FateRule {
        nightmare: true,
        ..FateRule::default()
    });
    let (hero, dream) = (&m.fighters[HERO], &m.fighters[BOSS]);
    assert_eq!(
        (hero.life_max, hero.life_bars, hero.possessed),
        (life, 1, false)
    );
    assert_eq!(
        (dream.life_max, dream.life, dream.life_bars, dream.possessed),
        (life * 5.0, life * 5.0, 5, true)
    );
    assert_eq!(m.round_ticks, 3000);
}
