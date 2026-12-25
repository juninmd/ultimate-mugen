use super::screen;
use crate::app::{App, Screen};
use crate::settings::{Settings, BACKUP_FILE};

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let saved_backup = crate::storage::read(BACKUP_FILE);
    let original = app.settings;
    let mut demo = Settings::default();
    demo.rounds = 2;
    demo.life = 3;
    demo.difficulty = 7;
    demo.lang = crate::i18n::Lang::Pt;
    app.settings = demo;
    app.ai_level = demo.difficulty;
    crate::i18n::set(demo.lang);
    app.screen = Screen::Settings {
        tab: 6,
        cur: 3,
        from_fight: false,
    };
    screen(app, dir, "settings-backup-rows", 30).await;
    app.export_settings_action();
    app.screen = Screen::Settings {
        tab: 6,
        cur: 3,
        from_fight: false,
    };
    screen(app, dir, "settings-backup-exported", 20).await;
    let expected = Settings::parse_backup(&crate::storage::read(BACKUP_FILE).unwrap()).unwrap();
    app.settings = Settings::default();
    app.ai_level = app.settings.difficulty;
    let imported = app.import_settings_action();
    assert!(imported, "valid backup must import");
    assert_eq!(app.settings, expected);
    app.screen = Screen::Settings {
        tab: 6,
        cur: 4,
        from_fight: false,
    };
    screen(app, dir, "settings-backup-imported", 20).await;
    crate::storage::write(BACKUP_FILE, "not a valid settings backup");
    let before_invalid = app.settings;
    let imported = app.import_settings_action();
    assert!(!imported, "invalid backup must be rejected");
    assert_eq!(app.settings, before_invalid);
    app.screen = Screen::Settings {
        tab: 6,
        cur: 4,
        from_fight: false,
    };
    screen(app, dir, "settings-backup-invalid", 20).await;
    app.settings = original;
    app.ai_level = original.difficulty;
    crate::i18n::set(original.lang);
    match saved_backup {
        Some(text) => crate::storage::write(BACKUP_FILE, &text),
        None => {
            #[cfg(not(target_arch = "wasm32"))]
            let _ = std::fs::remove_file(crate::storage::beside_config(BACKUP_FILE));
        }
    }
}
