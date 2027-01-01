use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::session::Pilot;
use crate::shots::find;
use crate::story::{epilogue, Phase, StoryRun};

const SETTLE_TICKS: usize = 150;
const IDLE_TICKS: i32 = 4096;

async fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.frame().await;
        next_frame().await;
    }
}

async fn cap_screen(app: &mut App, dir: &str, name: &str, warm: usize) {
    frames(app, warm).await;
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

async fn cap_fight(app: &mut App, dir: &str, name: &str) {
    for pass in 0..2 {
        app.draw_session_only();
        app.story_hud();
        if pass == 1 {
            get_screen_data().export_png(&format!("{dir}/{name}.png"));
            println!("shot {name}");
        }
        next_frame().await;
    }
}

fn settle(app: &mut App) {
    for _ in 0..600 {
        if app.session.as_ref().is_none_or(|s| s.m.round_state == 2) {
            break;
        }
        let App {
            session, c, audio, ..
        } = app;
        if let Some(s) = session.as_mut() {
            s.step_visual(c, audio);
        }
    }
    if let Some(s) = app.session.as_mut() {
        for pilot in s.pilots.iter_mut() {
            *pilot = Pilot::Replay(vec![0; IDLE_TICKS as usize], 0);
        }
    }
    for _ in 0..SETTLE_TICKS {
        let App {
            session, c, audio, ..
        } = app;
        if let Some(s) = session.as_mut() {
            s.step_visual(c, audio);
        }
    }
}

fn story_run(
    app: &mut App,
    hero: usize,
    stage: usize,
    phase: Phase,
    choices: Vec<u8>,
) -> &mut StoryRun {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = stage;
    run.phase = phase;
    run.pacts.choices = choices;
    run.score = 4800 + stage as i64 * 1500;
    run.life = 0.62;
    app.story = Some(run);
    app.story.as_mut().unwrap()
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    story_run(app, hero, 1, Phase::Cleared, vec![]);
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "story-pacts-01-decision-alley", 30).await;

    app.decide_pact(1);
    let after = app
        .story
        .as_ref()
        .map(|run| (run.pacts.choices.clone(), run.score, run.life))
        .unwrap_or_default();
    println!("pact 1 chose side 1: {:?}", after);
    cap_screen(app, dir, "story-pacts-02-outcome", 30).await;

    cap_screen(app, dir, "pact-summary_after-02-outcome-choices", 30).await;

    story_run(app, hero, 1, Phase::Intro, vec![1]);
    app.screen = Screen::Story { t: 8.0 };
    cap_screen(app, dir, "story-pacts-03-witness-subway", 30).await;

    story_run(app, hero, 1, Phase::Intro, vec![1]);
    app.story_prepare_fight();
    app.start_fight().await;
    settle(app);
    cap_fight(app, dir, "story-pacts-04-fight-sigils").await;
    app.session = None;

    story_run(app, hero, 2, Phase::Cleared, vec![1]);
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "story-pacts-05-decision-subway", 30).await;

    story_run(app, hero, 3, Phase::Cleared, vec![1, 0]);
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "story-pacts-06-decision-bamboo", 30).await;

    {
        let run = story_run(app, hero, 4, Phase::Intro, vec![1, 0, 0]);
        run.wave = run.stage_def().waves.len();
        run.prefight = 1;
    }
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "story-pacts-07-rooftop-prefight", 30).await;

    let player = app.player_char_id();
    let name = app
        .reg
        .chars
        .get(app.sel.0)
        .map_or("", |entry| entry.name.as_str())
        .to_string();
    let base_beats = epilogue::of_named(&player, &name, None)
        .map(|script| script.beats(crate::profile::lang()).len())
        .unwrap_or(0);
    {
        let run = story_run(app, hero, 4, Phase::Intro, vec![1, 0, 0]);
        run.wave = run.stage_def().waves.len();
        run.won_fight(0, 1.0);
        run.epilogue = base_beats;
    }
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "story-pacts-08-ending-iron", 30).await;
    app.session = None;
}
