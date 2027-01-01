use crate::app::{App, Screen};
use crate::gfx::*;
use crate::story::checkpoint::Checkpoint;

pub(super) async fn frames(app: &mut App, count: usize) {
    for _ in 0..count { app.frame().await; next_frame().await; }
}

fn make_checkpoint(app: &App) -> Option<(Checkpoint, usize)> {
    let hero = (0..app.reg.chars.len()).find(|&i| !app.reg.chars[i].broken.get())?;
    let key = app.reg.chars[hero].key.clone();
    let json = format!(
        r#"{{"version":3,"campaign":"default","fighter":"{}","palette":1,"stage":4,"arena":"dojo","score":12500,"life":0.72,"credits":2,"seed":7,"pacts":[1,0,1],"mercy":null,"wave":0,"prefight":0,"helper":"Pending","briefing":0,"approach":0,"branch":0,"branch_choices":[1,0]}}"#,
        key
    );
    let checkpoint: Checkpoint = serde_json::from_str(&json).ok()?;
    checkpoint.restore()?;
    Some((checkpoint, hero))
}

pub async fn run(app: &mut App, dir: &str) {
    let Some((checkpoint, hero)) = make_checkpoint(app) else { return; };
    app.screen = Screen::StoryCheckpoint { checkpoint: checkpoint.clone(), hero, cur: 0 };
    frames(app, 30).await;
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/story-checkpoint-menu.png"));
    println!("shot story-checkpoint-menu");
    next_frame().await;

    app.screen = Screen::StoryCodex { checkpoint, hero, cur: 1 };
    frames(app, 30).await;
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/story-chapter-codex.png"));
    println!("shot story-chapter-codex");
    next_frame().await;
}
