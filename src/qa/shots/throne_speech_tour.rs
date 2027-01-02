//! Captures Arcade Throne Speech evidence (post-clear speech choice + legacy cards).
//! UME_SHOTS_ONLY=throne-speech UME_LANG=en LC_ALL=en_US.UTF-8 xvfb-run -a <bin> --shots <dir> --res 1280x720 --mute
use super::screen;
use crate::app::arcade::{ArcadeBout, ArcadeRun};
use crate::app::{App, Mode, Screen};
use crate::gfx::next_frame;
use crate::i18n::Lang;
use crate::shots::find;

fn bout(foe: usize, won: bool, boss: bool) -> ArcadeBout {
    ArcadeBout { foe, won, boss }
}

async fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.frame().await;
        next_frame().await;
    }
}

fn cleared_run(hero: usize, boss: usize) -> ArcadeRun {
    let mut run = ArcadeRun::new(vec![hero, boss], None, None);
    run.boss = Some(boss);
    run.chronicle.bouts = vec![
        bout(hero, true, false),
        bout(boss, true, false),
        bout(hero, true, false),
        bout(boss, false, false),
        bout(hero, true, false),
        bout(boss, true, true),
    ];
    run
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    let boss = if app.reg.chars.len() > 1 { 1 } else { hero };
    println!("throne-speech: roster={} hero={hero} boss={boss}", app.reg.chars.len());
    app.settings.lang = Lang::En;
    crate::i18n::set(Lang::En);
    app.mode = Mode::Arcade;
    app.sel = (hero, boss, app.sel.2);

    // Choice screen (page 0 auto-selected for cleared unsealed run).
    let mut run = cleared_run(hero, boss);
    run.chronicle.speech_pick = 1;
    app.arcade = Some(run);
    app.screen = Screen::Cutscene { kind: 220, page: 0, t: 5.0 };
    frames(app, 10).await;
    app.trans = 0.0;
    app.frame().await;
    crate::gfx::get_screen_data().export_png(&format!("{dir}/after-throne-speech-choice.png"));
    println!("shot after-throne-speech-choice");
    next_frame().await;

    // Legacy sealed - Oathkeeper.
    if let Some(run) = app.arcade.as_mut() {
        run.chronicle.legacy = 1;
        run.chronicle.speech_done = true;
        run.chronicle.speech_pick = 1;
    }
    app.screen = Screen::Cutscene { kind: 220, page: 1, t: 5.0 };
    screen(app, dir, "after-legacy-oath", 30).await;

    // Legacy sealed - Wanderer.
    if let Some(run) = app.arcade.as_mut() {
        run.chronicle.legacy = 2;
        run.chronicle.speech_done = true;
        run.chronicle.speech_pick = 2;
    }
    app.screen = Screen::Cutscene { kind: 220, page: 1, t: 5.0 };
    screen(app, dir, "after-legacy-wanderer", 30).await;

    app.arcade = None;
}
