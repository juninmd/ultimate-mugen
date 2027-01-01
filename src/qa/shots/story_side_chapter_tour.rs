use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::find;
use crate::story::{campfire, pact, Phase, StoryRun};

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

fn cleared_with_pact(app: &mut App, hero: usize, stage: usize, side: u8, side_seen: u8) {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = stage;
    run.phase = Phase::Cleared;
    run.score = 12400 + stage as i64 * 1000;
    run.life = 0.62;
    run.campfire = campfire::DONE;
    run.tally = Some(crate::story::StageTally::new(
        stage.saturating_sub(1),
        2000,
        0.62,
    ));
    run.pacts.choices = (0..stage.saturating_sub(1)).map(|_| 0u8).collect();
    pact::choose(&mut run.pacts, stage.saturating_sub(1), side).unwrap();
    run.side_seen = side_seen;
    app.story = Some(run);
    app.screen = Screen::Story { t: 1.0 };
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kfm");
    cleared_with_pact(app, hero, 1, 0, 0xFF);
    cap_screen(app, dir, "before-no-side-chapter", 40).await;

    cleared_with_pact(app, hero, 1, 0, 0);
    cap_screen(app, dir, "after-side-chapter-pact-lantern", 40).await;

    cleared_with_pact(app, hero, 1, 1, 0);
    cap_screen(app, dir, "after-side-chapter-pact-razor", 40).await;

    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = 2;
    run.phase = Phase::Cleared;
    run.score = 18100;
    run.life = 0.55;
    run.campfire = campfire::DONE;
    run.tally = Some(crate::story::StageTally::new(1, 2000, 0.55));
    run.pacts.choices = vec![0];
    run.branch_choices = vec![1];
    run.side_seen = 0b00001;
    app.story = Some(run);
    app.screen = Screen::Story { t: 1.0 };
    cap_screen(app, dir, "after-side-chapter-road-detour", 40).await;
}
