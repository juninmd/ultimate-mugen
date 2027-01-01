use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::find;
use crate::story::{Phase, StoryRun};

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

fn cleared_run(app: &mut App, hero: usize, stage: usize, campfire: u8) {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = stage;
    run.phase = Phase::Cleared;
    run.score = 9200 + stage as i64 * 1000;
    run.life = 0.58;
    run.campfire = campfire;
    run.tally = Some(crate::story::StageTally::new(stage.saturating_sub(1), 2000, 0.58));
    app.story = Some(run);
    app.screen = Screen::Story { t: 1.0 };
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kfm");
    // Before: cleared stage screen with no campfire (legacy flow).
    cleared_run(app, hero, 1, 0);
    cap_screen(app, dir, "before-cleared-no-campfire", 40).await;

    // After: new post-boss campfire dialogue with branching choice.
    cleared_run(app, hero, 1, 1);
    cap_screen(app, dir, "after-campfire-choice", 40).await;

    // After choice: Rest applied, life recovered going into next stage intro.
    if let Some(run) = app.story.as_mut() {
        crate::story::campfire::apply(run, crate::story::campfire::Boon::Rest);
        run.phase = Phase::Intro;
        run.campfire = 0;
    }
    app.screen = Screen::Story { t: 1.0 };
    cap_screen(app, dir, "after-campfire-rest-intro", 30).await;
}
