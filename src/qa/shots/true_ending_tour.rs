use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::find;
use crate::story::{epilogue, Phase, StoryRun};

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

fn setup(pacts: Vec<u8>, roads: Vec<u8>) -> StoryRun {
    let mut run = StoryRun::default();
    run.stage = 4;
    run.phase = Phase::Victory;
    run.pacts.choices = pacts;
    run.branch_choices = roads;
    run.branch = 1;
    run.score = 42000;
    run.life = 0.78;
    run
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    let name = app
        .reg
        .chars
        .get(hero)
        .map_or("", |entry| entry.name.as_str())
        .to_string();
    let base_beats = epilogue::of_named(&app.reg.chars[hero].key, &name, None)
        .map(|script| script.beats(crate::profile::lang()).len())
        .unwrap_or(0);

    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = setup(vec![0, 0, 0], vec![1, 1]);
    run.epilogue = base_beats;
    app.story = Some(run);
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "story-true-ending-end-card", 30).await;

    if let Some(run) = app.story.as_mut() {
        run.epilogue = 0;
    }
    app.screen = Screen::Story { t: 1.2 };
    cap_screen(app, dir, "story-true-ending-epilogue-seal", 30).await;
}
