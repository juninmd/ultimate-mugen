use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::find;
use crate::story::{Phase, StageTally, StoryRun};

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

fn branch_run(app: &mut App, hero: usize, stage: usize, choices: Vec<u8>) {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = stage;
    run.phase = Phase::Cleared;
    run.campfire = crate::story::campfire::DONE;
    run.branch_choices = choices;
    run.pacts.choices = vec![0, 1, 0];
    run.score = 9200 + stage as i64 * 1000;
    run.life = 0.62;
    run.tally = Some(StageTally::new(stage.saturating_sub(1), 2000, 0.62));
    app.story = Some(run);
    app.screen = Screen::Story { t: 2.0 };
}

fn open_road(app: &mut App, road: u8) {
    if let Some(run) = app.story.as_mut() {
        crate::story::branch::apply(run, road);
        run.phase = Phase::Intro;
        run.campfire = 0;
        run.briefing = crate::story::briefing::PAGES;
        run.approach = 1;
    }
    app.screen = Screen::Story { t: 8.0 };
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");

    branch_run(app, hero, 2, Vec::new());
    cap_screen(app, dir, "after-01-road-choice-neon", 45).await;

    branch_run(app, hero, 2, Vec::new());
    open_road(app, 0);
    cap_screen(app, dir, "after-02-main-road-intro", 60).await;

    branch_run(app, hero, 2, Vec::new());
    open_road(app, 1);
    cap_screen(app, dir, "after-03-alternate-road-intro", 60).await;

    let rival = find(app, "kfm");
    branch_run(app, rival, 4, vec![0]);
    cap_screen(app, dir, "after-04-road-choice-volcano", 45).await;
}
