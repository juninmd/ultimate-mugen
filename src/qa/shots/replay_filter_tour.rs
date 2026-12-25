use super::{find, screen, stage};
use crate::app::{App, Mode, Screen};

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Cpu;
    app.sel = (find(app, "akio"), find(app, "lian"), stage(app, "plains"));
    app.refresh_replays();
    app.set_replay_filter("");
    app.screen = Screen::Replays { cur: 0 };
    screen(app, dir, "replay-filter-all", 20).await;
    app.set_replay_filter("lian plains");
    app.screen = Screen::Replays { cur: 0 };
    screen(app, dir, "replay-filter-hit", 12).await;
    app.set_replay_filter("zzz");
    app.screen = Screen::Replays { cur: 0 };
    screen(app, dir, "replay-filter-empty", 12).await;
    app.set_replay_filter("");
}
