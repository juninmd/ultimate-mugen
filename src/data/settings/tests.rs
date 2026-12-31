use super::window::{parse_res_arg, parse_window};
use super::*;

#[test]
fn window_size_prefers_saved_window_over_preset() {
    let mut s = Settings::default();
    assert_eq!(s.window_size(), (1920, 1080));
    s.window = (1000, 700);
    assert_eq!(s.window_size(), (1000, 700));
    s.window = (10, 10);
    assert_eq!(s.window_size(), (1920, 1080));
}

#[test]
fn window_string_round_trips_and_rejects_garbage() {
    assert_eq!(parse_window("1366x768"), (1366, 768));
    assert_eq!(parse_window("junk"), (0, 0));
    assert_eq!(parse_window("12x"), (0, 0));
}

#[test]
fn res_arg_accepts_wxh_and_rejects_sizes_that_break_the_surface() {
    assert_eq!(parse_res_arg("2560x1440"), Some((2560, 1440)));
    assert_eq!(parse_res_arg("1280X720"), Some((1280, 720)));
    assert_eq!(parse_res_arg("0x0"), None);
    assert_eq!(parse_res_arg("0x720"), None);
    assert_eq!(parse_res_arg("100x100"), None);
    assert_eq!(parse_res_arg("99999x99999"), None);
    assert_eq!(parse_res_arg("junk"), None);
    assert_eq!(parse_res_arg("1280x"), None);
}

#[test]
fn watch_reports_only_after_the_resize_settles() {
    let mut w = WindowWatch::default();
    assert_eq!(w.observe((900, 600), 0.1, false, (0, 0)), None);
    assert_eq!(w.observe((900, 600), 0.5, false, (0, 0)), None);
    assert_eq!(w.observe((900, 600), 0.5, false, (0, 0)), Some((900, 600)));
    assert_eq!(w.observe((900, 600), 0.5, false, (900, 600)), None);
    assert_eq!(w.observe((910, 600), 2.0, false, (900, 600)), None);
}

#[test]
fn watch_ignores_fullscreen_and_minimised_windows() {
    let mut w = WindowWatch::default();
    for _ in 0..10 {
        assert_eq!(w.observe((1920, 1080), 0.5, true, (0, 0)), None);
    }
    for _ in 0..10 {
        assert_eq!(w.observe((0, 0), 0.5, false, (0, 0)), None);
    }
}

#[test]
fn version_one_files_load_with_new_defaults() {
    let s = Settings::from_text("fullscreen=1\nres=3\nquality=2\nfps=1\nfx=1\nimpact_lv=0\n");
    assert!(s.fullscreen && s.fps);
    assert_eq!((s.res, s.quality, s.fx, s.impact), (7, 2, 1, 0));
    assert_eq!(
        (s.vsync, s.master, s.rounds, s.lang),
        (true, 8, 1, crate::i18n::Lang::En)
    );
}

#[test]
fn text_round_trips() {
    let s = Settings {
        vsync: false,
        fps_cap: 3,
        master: 3,
        music: 0,
        sfx: 7,
        voice: 4,
        mute: true,
        rumble: false,
        difficulty: 7,
        round_time: 3,
        rounds: 2,
        life: 4,
        auto_update: false,
        show_boxes: true,
        story_enabled: false,
        skip_intros: true,
        mugen_only: true,
        lang: crate::i18n::Lang::En,
        ..Settings::default()
    };
    assert_eq!(Settings::from_text(&s.to_text()), s);
}

#[test]
fn rumble_preference_round_trips_and_reaches_the_input_hub() {
    assert!(Settings::default().rumble);
    let off = Settings::from_text("rumble=0\n");
    assert!(!off.rumble);
    off.apply_rumble();
    assert!(!crate::input::rumble::enabled());
    let on = Settings::from_text(
        &Settings {
            rumble: true,
            ..off
        }
        .to_text(),
    );
    assert!(on.rumble);
    on.apply_rumble();
    assert!(crate::input::rumble::enabled());
}

#[test]
fn garbage_is_clamped() {
    let s = Settings::from_text("master=99\nres=abc\nlife=42\ndifficulty=0\nrounds=-1\n");
    assert_eq!(
        (s.master, s.res, s.life, s.difficulty, s.rounds),
        (VOLUME_STEPS, DEFAULT_RES, LIFE_PERCENT.len() - 1, 1, 1)
    );
}

#[test]
fn rules_follow_the_chosen_options() {
    let r = Settings {
        round_time: 3,
        rounds: 2,
        life: 3,
        ..Settings::default()
    }
    .rules();
    assert_eq!(
        (r.rounds_to_win, r.round_ticks, r.life_percent),
        (3, 0, 150)
    );
    assert_eq!(Settings::default().rules(), Rules::default());
}

#[test]
fn gameplay_options_reach_the_rules() {
    let r = Settings {
        single_round: true,
        classic_pushbox: false,
        team_life_share: false,
        game_speed: 4,
        ..Settings::default()
    }
    .rules();
    assert!(r.single_round && !r.classic_pushbox && !r.team_life_share);
    assert!((r.game_speed - GAME_SPEEDS[4]).abs() < 1e-6);
    let s = Settings {
        single_round: true,
        classic_pushbox: false,
        team_life_share: false,
        game_speed: 4,
        ..Settings::default()
    };
    assert_eq!(Settings::from_text(&s.to_text()), s);
}

#[test]
fn mute_silences_master() {
    assert_eq!(
        Settings {
            mute: true,
            ..Settings::default()
        }
        .master_gain(),
        0.0
    );
    assert!((Settings::default().master_gain() - 0.8).abs() < 1e-6);
}

#[test]
fn input_history_is_on_by_default_and_round_trips_when_off() {
    assert!(Settings::default().input_history);
    let off = Settings {
        input_history: false,
        ..Settings::default()
    };
    assert!(!Settings::from_text(&off.to_text()).input_history);
    assert!(!Settings::from_text("input_history=0\n").input_history);
}

#[test]
fn grid_preset_survives_a_save_and_load() {
    let mut s = Settings::default();
    s.grid = 2;
    let back = Settings::from_text(&s.to_text());
    assert_eq!(back.grid, 2);
    assert_eq!(Settings::default().grid, 1);
}

#[test]
fn legacy_res_index_maps_to_the_same_size_and_new_sizes_round_trip() {
    let legacy = Settings::from_text("res=0\n");
    assert_eq!(RESOLUTIONS[legacy.res].0, 1280);
    let legacy_4k = Settings::from_text("res=3\n");
    assert_eq!(RESOLUTIONS[legacy_4k.res].0, 3840);
    let mut s = Settings::default();
    s.res = 0;
    assert_eq!(Settings::from_text(&s.to_text()).res, 0);
}

#[test]
fn choosing_a_resolution_drops_the_saved_window_and_fullscreen() {
    let mut s = Settings {
        window: (1000, 700),
        fullscreen: true,
        ..Settings::default()
    };
    s.step_resolution(-1);
    assert_eq!(s.window_size(), (1280, 720));
    assert!(!s.fullscreen);
    s.res = 0;
    s.step_resolution(-1);
    assert_eq!(s.res, RESOLUTIONS.len() - 1);
}
