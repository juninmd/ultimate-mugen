use super::*;

fn custom_settings() -> Settings {
    Settings {
        fullscreen: true,
        res: 3,
        quality: 2,
        fx: 1,
        impact: 1,
        vsync: false,
        fps_cap: 2,
        master: 5,
        music: 4,
        sfx: 7,
        voice: 3,
        mute: true,
        rumble: false,
        difficulty: 7,
        round_time: 2,
        rounds: 2,
        life: 4,
        single_round: true,
        classic_pushbox: false,
        knockdown: 2,
        team_life_share: false,
        game_speed: 3,
        survival_recovery: 4,
        survival_best: 12345,
        pal1: 6,
        pal2: 9,
        grid: 2,
        sort: 3,
        auto_update: false,
        show_boxes: true,
        story_enabled: false,
        skip_intros: true,
        mugen_only: true,
        lang: crate::i18n::Lang::Pt,
        simple: [1, -1],
        ..Settings::default()
    }
}

#[test]
fn exported_text_round_trips_through_validation() {
    let settings = custom_settings();
    let parsed = Settings::parse_backup(&settings.to_text()).expect("valid backup");
    assert_eq!(parsed, settings);
}

#[test]
fn default_settings_export_is_still_a_valid_backup() {
    let parsed = Settings::parse_backup(&Settings::default().to_text()).expect("valid defaults");
    assert_eq!(parsed, Settings::default());
}

#[test]
fn older_version_and_bom_are_accepted() {
    let text = "\u{feff}version=1\nmaster=3\n";
    assert_eq!(Settings::parse_backup(text).unwrap().master, 3);
}

#[test]
fn invalid_files_are_rejected_instead_of_resetting_settings() {
    assert_eq!(Settings::parse_backup(""), Err(BackupError::Invalid));
    assert_eq!(
        Settings::parse_backup("not a settings file"),
        Err(BackupError::Invalid)
    );
    assert_eq!(
        Settings::parse_backup("version=2\n"),
        Err(BackupError::Invalid)
    );
    assert_eq!(
        Settings::parse_backup("master=3\n"),
        Err(BackupError::Invalid)
    );
    assert_eq!(
        Settings::parse_backup("version=abc\nmaster=3\n"),
        Err(BackupError::Invalid)
    );
    assert_eq!(
        Settings::parse_backup("version=0\nmaster=3\n"),
        Err(BackupError::Invalid)
    );
    assert_eq!(
        Settings::parse_backup("version=2\nfoo=bar\n"),
        Err(BackupError::Invalid)
    );
    assert_eq!(
        Settings::parse_backup("version=2\nmaster=3\0\n"),
        Err(BackupError::Invalid)
    );
}

#[test]
fn future_versions_and_oversized_files_are_rejected() {
    let future = format!("version={}\nmaster=3\n", FORMAT_VERSION + 1);
    assert_eq!(
        Settings::parse_backup(&future),
        Err(BackupError::NewerVersion)
    );
    let huge = format!("version=2\nmaster=3\n{}", "x".repeat(MAX_BACKUP_LEN));
    assert_eq!(Settings::parse_backup(&huge), Err(BackupError::TooLarge));
}

#[test]
fn out_of_range_values_are_clamped_on_import() {
    let text = "version=2\nmaster=99\ndifficulty=0\nlife=42\nrounds=99\nlang=xx\n";
    let parsed = Settings::parse_backup(text).unwrap();
    assert_eq!(parsed.master, VOLUME_STEPS);
    assert_eq!(parsed.difficulty, 1);
    assert_eq!(parsed.life, LIFE_PERCENT.len() - 1);
    assert_eq!(parsed.rounds, ROUNDS_TO_WIN.len() - 1);
    assert_eq!(parsed.lang, crate::i18n::Lang::Pt);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn storage_export_and_import_round_trip() {
    let name = format!("ultimate-mugen-test-{}.cfg", std::process::id());
    let settings = custom_settings();
    settings.write_backup(&name).expect("write backup");
    let restored = Settings::read_backup(&name).expect("read backup");
    assert_eq!(restored, settings);
    let _ = std::fs::remove_file(crate::storage::beside_config(&name));
    let _ = std::fs::remove_file(crate::storage::beside_config(&format!("{name}.tmp")));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn missing_backup_reports_a_specific_error() {
    let name = format!("ultimate-mugen-missing-{}.cfg", std::process::id());
    assert_eq!(Settings::read_backup(&name), Err(BackupError::Missing));
}
