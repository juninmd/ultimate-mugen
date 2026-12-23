use crate::support;

use support::mugen_char;
use ume_engine::common::{common_def, flat_stage};
use ume_engine::matchs::{Match, ARENA_PLATFORMS, BOSS_ARENA_HALF_WIDTH};

const SLAB_CAPS: f32 = 80.0;
const SLAB_SPAN: f32 = 80.0;
const TIER: f32 = 52.0;
const SIDE_JUMP: f32 = 160.0;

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
    for &(left, right, top) in arena(true).arena_layout().platforms {
        let spans = (right - left - SLAB_CAPS) / SLAB_SPAN;
        assert!(
            spans >= 1.0 && spans.fract() == 0.0,
            "{left}..{right} is not two caps plus whole spans"
        );
        assert!(left > -BOSS_ARENA_HALF_WIDTH && right < BOSS_ARENA_HALF_WIDTH);
        assert!(top < 0.0 && top % TIER == 0.0);
    }
}

#[test]
fn every_slab_can_be_climbed_from_the_tier_below() {
    let m = arena(true);
    let platforms = m.arena_layout().platforms;
    for &(left, right, top) in platforms.iter().filter(|p| p.2 < -TIER) {
        let step = platforms
            .iter()
            .any(|&(l, r, t)| t == top + TIER && l - right < SIDE_JUMP && left - r < SIDE_JUMP);
        assert!(step, "nothing below {left}..{right} at {top}");
    }
}
