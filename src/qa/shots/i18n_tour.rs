use super::{find, screen};
use crate::app::{App, Mode, Screen};
use crate::i18n::{Lang, LANGS};

const AFTER_WIPE: usize = 45;

pub(super) async fn run(app: &mut App, dir: &str) {
    for (lang, _) in LANGS {
        app.settings.lang = lang;
        crate::i18n::set(lang);
        let code = lang.code();
        app.screen = Screen::Menu { cur: 11 };
        screen(app, dir, &format!("{code}-menu"), 40).await;
        app.mode = Mode::Tower;
        app.tower_begin(find(app, "kaito"));
        app.screen = Screen::Tower { t: 1.0 };
        screen(app, dir, &format!("{code}-tower"), AFTER_WIPE).await;
        app.screen = Screen::Mugen { view: 0, page: 0 };
        screen(app, dir, &format!("{code}-import"), AFTER_WIPE).await;
        app.screen = Screen::Market;
        screen(app, dir, &format!("{code}-market"), AFTER_WIPE).await;
        app.screen = Screen::Controls;
        screen(app, dir, &format!("{code}-controls"), AFTER_WIPE).await;
        app.screen = Screen::Replays { cur: 0 };
        screen(app, dir, &format!("{code}-replays"), AFTER_WIPE).await;
        for tab in [0usize, 3, 4, 5] {
            app.screen = Screen::Settings {
                tab,
                cur: 1,
                from_fight: false,
            };
            screen(app, dir, &format!("{code}-settings-{tab}"), AFTER_WIPE).await;
        }
        app.mode = Mode::Arcade;
        app.sel.0 = find(app, "kaito");
        app.arcade_climb(app.sel.0, None, app.boss_idx());
        if let Some(run) = app.arcade.as_mut() {
            run.index = 2;
            app.sel.1 = run.ladder[2];
        }
        app.screen = Screen::Vs { t: 1.2, step: 0 };
        screen(app, dir, &format!("{code}-arcade-vs"), 2).await;
        app.arcade = None;
        app.mode = Mode::Cpu;
        app.screen = Screen::Select {
            cur: [find(app, "kaito"), find(app, "akio")],
            picking: 0,
            picked: [None, None],
        };
        screen(app, dir, &format!("{code}-select"), 60).await;
        app.screen = Screen::Stages { cur: 1 };
        screen(app, dir, &format!("{code}-stages"), AFTER_WIPE).await;
        app.screen = Screen::Title;
        screen(app, dir, &format!("{code}-title"), 30).await;
    }
    app.settings.lang = Lang::En;
    crate::i18n::set(Lang::En);
}
