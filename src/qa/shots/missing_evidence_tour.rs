//! Recaptures merged-without-evidence screens for PRs #1510 #1509 #1505 #1513.
//! UME_SHOTS_ONLY=missing-evidence UME_LANG=en LC_ALL=en_US.UTF-8 xvfb-run -a <bin> --shots <dir> --res 1280x720 --mute
use super::screen;
use crate::gfx::{next_frame, get_screen_data};
use crate::app::arcade::{ArcadeBout, ArcadeRun};
use crate::app::{App, Mode, Screen};
use crate::i18n::Lang;
use crate::shots::find;
use crate::story::{Phase, StoryRun};

fn bout(foe: usize, won: bool, boss: bool) -> ArcadeBout {
    ArcadeBout { foe, won, boss }
}

async fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.frame().await;
        next_frame().await;
    }
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    let rival = if app.reg.chars.len() > 1 { 1 } else { hero };
    println!(
        "missing-evidence: roster={} hero={hero} rival={rival}",
        app.reg.chars.len()
    );
    app.settings.lang = Lang::En;
    crate::i18n::set(Lang::En);

    standoff(app, dir, hero).await;
    transmission(app, dir, hero).await;
    chronicle(app, dir, hero, rival).await;
    destiny(app, dir, hero, rival).await;
}

async fn standoff(app: &mut App, dir: &str, hero: usize) {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = 0;
    run.wave = run.stage_wave_count();
    run.phase = Phase::Intro;
    run.prefight = 0;
    app.story = Some(run);
    app.screen = Screen::Story { t: 8.0 };
    screen(app, dir, "pr1510-boss-standoff-page", 40).await;

    if let Some(run) = app.story.as_mut() {
        run.prefight = 3;
    }
    app.screen = Screen::Story { t: 8.0 };
    screen(app, dir, "pr1510-boss-standoff-4panel", 40).await;
    app.story = None;
}

async fn transmission(app: &mut App, dir: &str, hero: usize) {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = 1;
    run.phase = Phase::Cleared;
    run.score = 12_000;
    run.pacts.choices = vec![0; 3];
    app.story = Some(run);
    app.screen = Screen::Story { t: 8.0 };
    screen(app, dir, "pr1513-fallen-transmission-en", 45).await;

    app.settings.lang = Lang::Pt;
    crate::i18n::set(Lang::Pt);
    app.screen = Screen::Story { t: 8.0 };
    screen(app, dir, "pr1513-transmissao-caida-pt", 45).await;

    app.settings.lang = Lang::En;
    crate::i18n::set(Lang::En);
    app.story = None;
}

async fn chronicle(app: &mut App, dir: &str, hero: usize, rival: usize) {
    app.mode = Mode::Arcade;
    app.sel = (hero, rival, app.sel.2);
    let mut run = ArcadeRun::new(vec![rival], None, None);
    run.boss = Some(rival);
    run.chronicle.bouts = vec![
        bout(hero, true, false),
        bout(rival, true, false),
        bout(hero, true, false),
        bout(rival, false, false),
        bout(hero, true, false),
        bout(rival, true, false),
        bout(hero, true, false),
        bout(rival, true, true),
    ];
    app.arcade = Some(run);
    app.screen = Screen::Cutscene {
        kind: 220,
        page: 0,
        t: 5.0,
    };
    // Warm up then wait for transition to finish (FADE_SECONDS = 0.42) so the full
    // "WAR CHRONICLE" title, fight list with WIN/LOSS and WINS/LOSSES totals are visible.
    frames(app, 30).await;
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/pr1505-war-chronicle.png"));
    println!("shot pr1505-war-chronicle");
    next_frame().await;
    app.arcade = None;
}

async fn destiny(app: &mut App, dir: &str, hero: usize, rival: usize) {
    app.mode = Mode::Arcade;
    app.sel = (hero, rival, app.sel.2);
    let mut run = ArcadeRun::new(vec![rival], None, None);
    run.destiny = 0;
    app.arcade = Some(run);
    app.screen = Screen::Cutscene {
        kind: 68,
        page: 0,
        t: 5.0,
    };
    screen(app, dir, "pr1509-destiny-choice", 25).await;

    for (path, stem) in [(1u8, "guardian"), (2u8, "conqueror")] {
        if let Some(run) = app.arcade.as_mut() {
            run.destiny = path;
        }
        app.screen = Screen::Cutscene {
            kind: 2,
            page: 5,
            t: 5.0,
        };
        screen(
            app,
            dir,
            &format!("pr1509-destiny-epilogue-{stem}"),
            45,
        )
        .await;
    }
    app.arcade = None;
}
