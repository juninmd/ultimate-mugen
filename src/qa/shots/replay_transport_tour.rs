use super::replay::hash;
use super::{find, screen, stage};
use crate::app::{self, App, Mode};
use crate::gfx::*;

async fn settle(app: &mut App) {
    for _ in 0..240 {
        if !app::replay_seek::is_seeking() {
            return;
        }
        app.frame().await;
    }
    panic!("replay seek did not converge");
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Watch;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
    app.team = None;
    app.replaying = None;
    app.start_fight().await;
    if let Some(s) = app.session.as_mut() {
        for _ in 0..420 {
            s.step_visual(&mut app.c, &mut app.audio);
        }
    }
    app.capture_replay();
    let total = app.session.as_ref().map(|s| s.rec.len()).unwrap_or(0);
    app.start_replay().await;
    if let Some(s) = app.session.as_mut() {
        for _ in 0..180 {
            s.step_visual(&mut app.c, &mut app.audio);
        }
    }
    screen(app, dir, "replay-transport-playing", 3).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    screen(app, dir, "replay-transport-paused", 2).await;
    let target = 360.min(total);
    let before_progress = app.session.as_ref().map(|s| s.rec.len()).unwrap_or(0);
    app::replay_seek::request(target);
    app.frame().await;
    let first_tick = app.session.as_ref().map(|s| s.rec.len()).unwrap_or(0);
    app.trans = 0.0;
    get_screen_data().export_png(&format!("{dir}/replay-transport-seek-progress.png"));
    println!("shot replay-transport-seek-progress");
    println!(
        "replay-transport: seek_progress start={before_progress} after_one_frame={first_tick} target={target}"
    );
    assert!(
        first_tick <= before_progress + crate::app::replay_seek::MAX_TICKS_PER_FRAME,
        "seek advanced {first_tick} from {before_progress} in one frame, over budget"
    );
    next_frame().await;
    settle(app).await;
    screen(app, dir, "replay-transport-seeked", 0).await;
    app::replay_seek::request(total);
    settle(app).await;
    screen(app, dir, "replay-transport-ended", 2).await;
    app::replay_seek::request(0);
    settle(app).await;
    let linear = {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..total {
            s.step_visual(c, audio);
        }
        hash(s)
    };
    app::replay_seek::request(120);
    settle(app).await;
    let seeked = {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..total.saturating_sub(120) {
            s.step_visual(c, audio);
        }
        hash(s)
    };
    assert_eq!(
        linear, seeked,
        "seek playback diverged from linear playback"
    );
    println!("replay-transport: seek_matches_linear=true total={total}");
    app.replaying = None;
}
