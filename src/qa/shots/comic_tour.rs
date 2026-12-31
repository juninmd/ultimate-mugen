use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::session::Pilot;
use crate::story::{prefight, HelperPick, Phase, StageTally, STAGES};
use ume_engine::ai::Ai;

const FIGHT_LIMIT_TICKS: usize = 4000;
const SETTLE_FRAMES: usize = 45;
const READ: f32 = 8.0;
const STRONG: f32 = 6.0;

fn wants(part: &str) -> bool {
    std::env::var("UME_COMIC").map_or(true, |only| only.split(',').any(|name| name == part))
}

async fn frames(app: &mut App, count: usize) {
    for _ in 0..count {
        app.frame().await;
        next_frame().await;
    }
}

async fn shot(app: &mut App, dir: &str, name: &str, at: f32) {
    app.screen = Screen::Story { t: at };
    frames(app, SETTLE_FRAMES).await;
    app.screen = Screen::Story { t: at };
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

async fn film(app: &mut App, dir: &str, name: &str, seconds: f32) {
    if std::env::var("UME_TOUR_BURST").is_err() {
        return;
    }
    frames(app, SETTLE_FRAMES).await;
    app.screen = Screen::Story { t: 0.0 };
    app.trans = 0.0;
    for frame in 0..(seconds * 20.0) as usize {
        frames(app, 2).await;
        app.frame().await;
        get_screen_data().export_png(&format!("{dir}/{name}-{frame:03}.png"));
        next_frame().await;
    }
}

fn at_boss(app: &mut App, stage: usize) {
    let Some(run) = app.story.as_mut() else {
        return;
    };
    run.stage = stage;
    run.wave = run.stage_wave_count();
    run.phase = Phase::Intro;
    app.story_prepare_fight();
}

async fn beat_boss(app: &mut App, stage: usize) {
    at_boss(app, stage);
    win(app).await;
}

pub(super) async fn win(app: &mut App) {
    app.start_fight().await;
    if let Some(s) = app.session.as_mut() {
        s.pilots[0] = Pilot::Cpu(Ai::new(7, 5));
        for f in
            s.m.fighters
                .iter_mut()
                .filter(|f| !f.is_helper && f.side == 0)
        {
            f.life_max *= STRONG;
            f.life *= STRONG;
            f.attack_mul *= STRONG;
        }
    }
    for _ in 0..FIGHT_LIMIT_TICKS {
        let App {
            session, c, audio, ..
        } = app;
        let Some(s) = session.as_mut() else { return };
        s.step_visual(c, audio);
        let over = s.m.round_state >= 3;
        app.journey_watch();
        if over {
            break;
        }
    }
    app.session = None;
}

pub(super) fn chosen_hero(app: &App) -> usize {
    std::env::var("UME_HERO").map_or(0, |name| crate::shots::find(app, &name))
}

pub async fn run(app: &mut App, dir: &str) {
    if let Ok(code) = std::env::var("UME_LANG") {
        app.settings.lang = crate::i18n::Lang::from_code(&code);
        crate::i18n::set(app.settings.lang);
    }
    let hero = chosen_hero(app);
    app.mode = Mode::Story;
    app.story_begin(hero);
    if wants("intro") {
        for at in [0.3, 1.6, 3.0] {
            shot(app, dir, &format!("comic-intro-1-at-{at}"), at).await;
        }
        film(app, dir, "film-intro", 7.0).await;
        for stage in 0..STAGES.len() {
            at_boss(app, stage);
            if let Some(run) = app.story.as_mut() {
                run.wave = 0;
            }
            shot(app, dir, &format!("comic-intro-{}", stage + 1), READ).await;
        }
    }
    if wants("defeat") {
        at_boss(app, 1);
        app.story_defeat_preview();
        shot(app, dir, "comic-defeat", READ).await;
    }
    if wants("talk") {
        at_boss(app, STAGES.len() - 1);
        for page in 0..prefight::PAGES {
            if let Some(run) = app.story.as_mut() {
                run.prefight = page;
            }
            shot(app, dir, &format!("comic-talk-{}", page + 1), READ).await;
        }
        if let Some(run) = app.story.as_mut() {
            run.prefight = prefight::PAGES;
            run.helper = HelperPick::Declined;
        }
        shot(app, dir, "comic-mercy", READ).await;
    }
    if !wants("cover") {
        return;
    }
    for stage in 0..STAGES.len() {
        beat_boss(app, stage).await;
        if let Some(run) = app.story.as_mut() {
            run.score = 12_000 * (stage as i64 + 1);
            run.stage = (stage + 1).min(STAGES.len() - 1);
            run.wave = 0;
            run.phase = Phase::Cleared;
            run.tally = Some(StageTally::new(stage, 2000, 0.8));
            run.pacts.choices = vec![0; (stage + 1).min(3)];
        }
        if stage + 1 < STAGES.len() {
            shot(app, dir, &format!("comic-cleared-{}", stage + 1), READ).await;
            if stage == 0 {
                film(app, dir, "film-cleared", 3.0).await;
            }
        }
    }
    if let Some(run) = app.story.as_mut() {
        run.phase = Phase::Victory;
        run.epilogue = usize::MAX;
    }
    shot(app, dir, "comic-cover", READ).await;
    film(app, dir, "film-cover", 4.0).await;
}
