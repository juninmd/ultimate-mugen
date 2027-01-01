use super::{find, screen, stage};
use crate::app::arcade::defeat_word::DEFEAT_WORD;
use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::i18n::Lang;

async fn place(app: &mut App, hero_id: &str, foe_id: &str, next_id: &str, boss: bool) {
    let hero = find(app, hero_id);
    let foe = find(app, foe_id);
    let next = find(app, next_id);
    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.replaying = None;
    app.ending_shown = false;
    app.sel = (hero, foe, stage(app, "dojo"));
    let run = ArcadeRun::new(vec![foe, next], None, None);
    app.arcade = Some(if boss {
        run.facing(Some(foe))
    } else {
        run.facing(None)
    });
    app.screen = Screen::Results { winner: 1, cur: 0 };
    app.trans = 0.0;
    app.frame().await;
    match app.screen {
        Screen::Cutscene { kind, .. } if kind == DEFEAT_WORD => {}
        _ => panic!("arcade loss did not open the defeat word"),
    }
    app.screen = Screen::Cutscene {
        kind: DEFEAT_WORD,
        page: 0,
        t: 0.9,
    };
}

pub async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.settings.lang = Lang::Pt;
    crate::i18n::set(Lang::Pt);

    // Ordinary defeat: the hero falls but answers back.
    place(app, "kaito", "bruno", "suzume", false).await;
    screen(app, dir, "after-defeat-word-generic", 18).await;

    // Canonical rival pair gets a curated defeat exchange.
    place(app, "kaito", "akio", "suzume", false).await;
    screen(app, dir, "after-defeat-word-rival", 18).await;

    // Losing to a boss gets the heavier "throne still stands" variant.
    place(app, "kaito", "oboro", "suzume", true).await;
    screen(app, dir, "after-defeat-word-boss", 18).await;

    app.arcade = None;
}
