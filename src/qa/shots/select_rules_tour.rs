use super::{screen, stage};
use crate::app::{cycle_rules, App, Mode, Screen};
use crate::settings::Settings;

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let original = app.settings;
    app.settings = Settings {
        lang: original.lang,
        ..Settings::default()
    };
    let count = app.reg.chars.len().max(1);
    let cur = [super::find(app, "kaname"), super::find(app, "valdric")];
    let cur = [cur[0].min(count - 1), cur[1].min(count - 1)];
    app.mode = Mode::Cpu;
    app.team = None;
    app.screen = Screen::Select {
        cur,
        picking: 0,
        picked: [None, None],
    };
    screen(app, dir, "select-rules-chip", 60).await;
    for _ in 0..2 {
        cycle_rules(&mut app.settings, 0, 1);
    }
    cycle_rules(&mut app.settings, 2, 1);
    app.open_rules();
    screen(app, dir, "select-rules-open", 20).await;
    app.close_rules();
    app.screen = Screen::Select {
        cur,
        picking: 0,
        picked: [None, None],
    };
    screen(app, dir, "select-rules-applied", 8).await;
    app.sel = (cur[0], cur[1], stage(app, "dojo"));
    app.replaying = None;
    app.start_fight().await;
    if let Some(session) = app.session.as_mut() {
        for _ in 0..900 {
            if session.m.round_state == 2 {
                break;
            }
            session.step_visual(&mut app.c, &mut app.audio);
        }
    }
    screen(app, dir, "fight-rules-applied", 2).await;
    app.close_rules();
    app.session = None;
    app.settings = original;
}
