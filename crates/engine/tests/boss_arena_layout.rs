use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::{Match, ARENA_PLATFORMS, ARENA_TIER, BOSS_ARENA_HALF_WIDTH};

const SLAB_CAPS: f32 = 80.0;
const SLAB_SPAN: f32 = 80.0;
const BOSS_TIER: f32 = 52.0;
const BOSS_SIDE_JUMP: f32 = 160.0;
const DOUBLE_JUMP: f32 = 130.0;
const POWER_ARENA_GAP: f32 = 300.0;

const MAPS: [(bool, f32, f32); 2] = [
    (true, BOSS_TIER, BOSS_SIDE_JUMP),
    (false, ARENA_TIER, DOUBLE_JUMP),
];

fn arena(boss: bool) -> Match {
    let mut m = Match::new(common_def(), None, flat_stage());
    m.add_player(mugen_char("hero", ""), 0, 0, 1);
    m.add_player(mugen_char("boss", ""), 1, 0, 2);
    m.start_round();
    if boss {
        assert!(m.enable_boss());
    } else {
        m.enable_power_arena();
    }
    while m.round_state != 2 {
        m.tick(&[0, 0]);
    }
    m
}

fn drop_hero(m: &mut Match, x: f32, y: f32) -> f32 {
    let f = &mut m.fighters[0];
    f.pos.x = x;
    f.pos.y = y;
    f.vel.y = 1.0;
    f.state_type = 'A';
    f.physics = 'A';
    m.tick(&[0, 0]);
    m.fighters[0].ground_level
}

#[test]
fn only_the_boss_fight_uses_the_boss_map() {
    let (boss, power) = (arena(true), arena(false));
    assert_eq!(boss.arena_half, BOSS_ARENA_HALF_WIDTH);
    assert_eq!(power.arena_layout().platforms, &ARENA_PLATFORMS[..]);
    assert_ne!(boss.arena_layout(), power.arena_layout());
}

#[test]
fn fighters_land_on_the_slabs_the_boss_map_draws_and_nowhere_else() {
    let mut m = arena(true);
    let (left, right, top) = m.arena_layout().platforms[0];
    assert_eq!(drop_hero(&mut m, (left + right) / 2.0, top - 20.0), top);
    let gap = -900.0;
    assert_eq!(
        drop_hero(&mut m, gap, -30.0),
        0.0,
        "no invisible power arena platform is left in the gap"
    );
}

#[test]
fn every_slab_fits_the_art_and_the_map() {
    for (boss, tier, _) in MAPS {
        let m = arena(boss);
        let half = m.arena_layout().half_period;
        for &(left, right, top) in m.arena_layout().platforms {
            let spans = (right - left - SLAB_CAPS) / SLAB_SPAN;
            assert!(
                spans >= 1.0 && spans.fract() == 0.0,
                "{left}..{right} is not two caps plus whole spans"
            );
            assert!(left > -half && right < half);
            assert!(top < 0.0 && top % tier == 0.0);
        }
    }
}

#[test]
fn every_slab_can_be_climbed_from_the_tier_below() {
    for (boss, tier, reach) in MAPS {
        let m = arena(boss);
        let platforms = m.arena_layout().platforms;
        for &(left, right, top) in platforms.iter().filter(|p| p.2 < -tier) {
            let step = platforms
                .iter()
                .any(|&(l, r, t)| t == top + tier && l - right < reach && left - r < reach);
            assert!(step, "nothing below {left}..{right} at {top}");
        }
    }
}

#[test]
fn power_arena_platforms_keep_a_wide_gap_on_every_tier() {
    let layout = arena(false).arena_layout();
    let wrap = layout.half_period * 2.0;
    for a in layout.platforms {
        for b in layout.platforms.iter().filter(|b| b.2 == a.2 && b.0 != a.0) {
            let gap = (b.0 - a.1).rem_euclid(wrap);
            assert!(gap >= POWER_ARENA_GAP, "{a:?} and {b:?} are {gap} px apart");
        }
    }
}
