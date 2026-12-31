use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::find;

async fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.frame().await;
        next_frame().await;
    }
}

async fn cap(app: &mut App, dir: &str, name: &str) {
    frames(app, 30).await;
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    app.mode = Mode::Story;
    app.sel.0 = hero;
    app.story_begin(hero);
    app.story_show_intro();
    cap(app, dir, "war-council-briefing").await;
    if let Some(run) = app.story.as_mut() {
        run.briefing = 1;
    }
    if let Screen::Story { t } = &mut app.screen {
        *t = 0.4;
    }
    cap(app, dir, "war-council-choice").await;
}
