use super::*;
use ume_engine::chardef::ImageData;
use ume_engine::common::flat_stage;

const WHITE_RGB: [f32; 3] = [1.0; 3];

fn peaks(guard: &mut FlashGuard, ticks: i64, lit: impl Fn(i64) -> bool) -> (usize, f32) {
    let (mut rises, mut top, mut last) = (0, 0.0f32, 0.0f32);
    for t in 1..=ticks {
        guard.begin(t, 1.0);
        if lit(t) {
            guard.offer(WHITE_RGB, 1.0, false);
        }
        if guard.alpha > last {
            rises += 1;
        }
        top = top.max(guard.alpha);
        last = guard.alpha;
    }
    (rises, top)
}

fn sheet(rgba: [u8; 4]) -> Arc<ImageData> {
    ImageData::new(8, 8, rgba.repeat(64))
}

fn match_with_explod(sprite: Arc<ImageData>, scale: f32) -> Match {
    let mut fx = CharDef::empty("flash_lab");
    fx.sprites.insert(
        (9021, 0),
        ume_engine::chardef::Sprite {
            image: Some(sprite),
            width: 8.0,
            height: 8.0,
            axis_x: 4.0,
            axis_y: 4.0,
            scale: 1.0,
        },
    );
    let air = ume_formats::air::parse_air("[Begin Action 1]\n9021,0, 0,0, 2,, A\n");
    fx.anims.extend(air);
    let fx = Arc::new(fx);
    let mut m = Match::new(fx.clone(), Some(fx), flat_stage());
    m.add_player(m.common.clone(), 0, 0, 1);
    m.spawn_fx(0, 1, 0.0, -60.0, false);
    m.explods[0].scale = [scale; 2];
    m
}

#[test]
fn strobing_white_becomes_at_most_two_soft_flashes_per_second() {
    let (rises, top) = peaks(&mut FlashGuard::default(), 60, |t| t % 5 == 0);
    assert!((1..=2).contains(&rises), "{rises} flashes in one second");
    assert!(
        top <= PEAK_ALPHA,
        "the scene must stay visible, alpha {top}"
    );
}

#[test]
fn a_held_white_screen_flashes_once_and_gives_the_scene_back() {
    let mut guard = FlashGuard::default();
    let (rises, _) = peaks(&mut guard, 240, |_| true);
    assert_eq!(rises, 1);
    assert_eq!(guard.alpha, 0.0);
}

#[test]
fn a_single_hit_still_flashes() {
    let (rises, top) = peaks(&mut FlashGuard::default(), 30, |t| t == 3);
    assert_eq!(rises, 1);
    assert_eq!(top, PEAK_ALPHA);
}

#[test]
fn reduced_effects_or_motion_turn_the_flash_off() {
    let mut guard = FlashGuard::default();
    guard.begin(1, 0.0);
    guard.offer(WHITE_RGB, 1.0, false);
    assert_eq!(guard.alpha, 0.0);
}

#[test]
fn redrawing_or_rolling_back_the_same_tick_does_not_flash_again() {
    let mut guard = FlashGuard::default();
    for t in [10, 10, 9, 10, 8, 9, 10] {
        guard.begin(t, 1.0);
        guard.offer(WHITE_RGB, 1.0, false);
    }
    assert_eq!(guard.since, Some(3));
    assert!(guard.alpha < PEAK_ALPHA);
}

#[test]
fn a_fullscreen_white_explod_is_taken_but_small_or_dark_ones_are_drawn() {
    let taken = |rgba, scale| {
        let m = match_with_explod(sheet(rgba), scale);
        FlashGuard::default().takes_explod(&m, &m.explods[0])
    };
    assert!(taken([255, 255, 255, 255], 999.0));
    assert!(
        !taken([255, 255, 255, 255], 4.0),
        "hit sparks keep their own art"
    );
    assert!(
        !taken([10, 10, 20, 255], 999.0),
        "super darkening is not a flash"
    );
    assert!(!taken([255, 255, 255, 0], 999.0));
}

#[test]
fn a_white_sheet_blackened_by_palfx_is_kept_as_a_dark_backdrop() {
    let mut m = match_with_explod(sheet([255; 4]), 999.0);
    m.explods[0].own_pal = false;
    m.fighters[0].palfx = Some(ume_engine::palette::PalFx::new(-1, [0.0; 3], [0.0; 3]));
    assert!(!FlashGuard::default().takes_explod(&m, &m.explods[0]));
}

#[test]
fn bright_env_color_is_guarded_and_dark_env_color_is_not() {
    assert!(is_guarded_env_color([255.0, 255.0, 255.0, 0.0]));
    assert!(is_guarded_env_color([255.0, 220.0, 120.0, 1.0]));
    assert!(!is_guarded_env_color([0.0, 0.0, 0.0, 1.0]));
}
