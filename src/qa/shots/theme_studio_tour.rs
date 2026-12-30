use super::{find, screen, stage};
use crate::app::{App, Mode, Screen};
use crate::tweaks::theme_edit::{self, ThemeAct};

const FILE: &str = "tweaks.toml";
const READY_LIMIT: usize = 600;
const FIGHT_TICKS: usize = 300;

fn step(app: &mut App, ticks: usize, until_ready: bool) {
    let App {
        session, c, audio, ..
    } = app;
    if let Some(s) = session.as_mut() {
        for _ in 0..ticks {
            if until_ready && s.m.round_state == 2 {
                break;
            }
            s.step_visual(c, audio);
        }
    }
}

async fn settings_shot(app: &mut App, dir: &str, name: &str, cur: usize) {
    app.screen = Screen::Settings {
        tab: 8,
        cur,
        from_fight: false,
    };
    screen(app, dir, name, 30).await;
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let saved = crate::storage::read(FILE);
    crate::storage::write(FILE, crate::tweaks::DEFAULT_TEXT);
    crate::tweaks::reload_now();

    settings_shot(app, dir, "theme-studio-default", 1).await;

    assert!(
        theme_edit::adjust(ThemeAct::Preset, 1),
        "preset must advance"
    );
    assert_eq!(theme_edit::current_preset(), "emerald");
    assert!(
        theme_edit::adjust(ThemeAct::Preset, 1),
        "preset must advance"
    );
    assert_eq!(theme_edit::current_preset(), "sunset");
    settings_shot(app, dir, "theme-studio-sunset", 1).await;

    assert!(
        theme_edit::adjust(ThemeAct::Accent, 1),
        "accent must change"
    );
    let accent = crate::tweaks::current().accent;
    assert_ne!(accent, crate::tweaks::Tweaks::default().accent);
    let stored = crate::storage::read(FILE).unwrap_or_default();
    assert!(stored.contains("preset = \"sunset\""), "{stored}");
    assert!(stored.contains("accent = \"#5c7cff\""), "{stored}");
    settings_shot(app, dir, "theme-studio-sunset-accent", 2).await;

    app.screen = Screen::Menu { cur: 0 };
    screen(app, dir, "theme-studio-sunset-menu", 40).await;

    app.mode = Mode::Watch;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
    app.start_fight().await;
    step(app, READY_LIMIT, true);
    step(app, FIGHT_TICKS, false);
    screen(app, dir, "theme-studio-sunset-fight", 0).await;

    assert!(theme_edit::adjust(ThemeAct::Reset, 1), "reset must apply");
    assert_eq!(theme_edit::current_preset(), "default");
    assert_eq!(crate::tweaks::current(), crate::tweaks::Tweaks::default());
    crate::storage::write(
        FILE,
        saved.as_deref().unwrap_or(crate::tweaks::DEFAULT_TEXT),
    );
    crate::tweaks::reload_now();
}
