use super::{find, frames, stage};
use crate::app::{App, Mode};
use crate::gfx::{get_screen_data, next_frame};

async fn snap(app: &mut App, dir: &str, name: &str) {
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Cpu;
    app.sel = (find(app, "kaito"), find(app, "garan"), stage(app, "dojo"));
    app.team = None;
    app.replaying = None;
    app.start_fight().await;
    // fill replay buffer while keeping fighters alive
    for _ in 0..12 {
        frames(app, 15).await;
        if let Some(s) = app.session.as_mut() {
            for f in s.m.fighters.iter_mut().filter(|f| !f.is_helper) {
                if f.life < f.life_max * 0.5 {
                    f.life = f.life_max * 0.5;
                }
            }
        }
    }
    snap(app, dir, "ko-replay-before").await;
    // force a decisive KO
    if let Some(s) = app.session.as_mut() {
        let def = s.m.root_indices()[1];
        s.m.fighters[def].life = 1.0;
    }
    let mut seen = false;
    for _ in 0..1800 {
        app.frame().await;
        next_frame().await;
        if app.session.as_ref().is_some_and(|s| s.ko_replay.active()) {
            for _ in 0..18 {
                app.frame().await;
                next_frame().await;
            }
            snap(app, dir, "ko-replay-active").await;
            seen = true;
            break;
        }
    }
    if !seen {
        snap(app, dir, "ko-replay-active").await;
    }
    app.session = None;
}
