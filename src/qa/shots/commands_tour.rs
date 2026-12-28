use super::screen;
use crate::app::{App, Screen};

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.screen = Screen::Select {
        cur: [0, 0],
        picking: 0,
        picked: [None, None],
    };
    screen(app, dir, "commands-before", 60).await;
    app.open_commands(0);
    screen(app, dir, "commands-open", 45).await;
    if let Some(energy) = app.commands_energy_start() {
        app.commands_highlight(energy);
    }
    screen(app, dir, "commands-energy", 45).await;
}
