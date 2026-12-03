use super::{find, screen};
use crate::app::{App, Mode, Screen};

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.screen = Screen::Menu { cur: 12 };
    screen(app, dir, "tournament-menu", 40).await;
    let hero = find(app, "kaito");
    app.mode = Mode::Tournament;
    app.tournament_begin(hero);
    screen(app, dir, "tournament-1-quarter", 20).await;
    app.tournament_win();
    screen(app, dir, "tournament-2-semi", 20).await;
    app.tournament_win();
    screen(app, dir, "tournament-3-final", 20).await;
    app.tournament_win();
    screen(app, dir, "tournament-4-champion", 20).await;
    app.tournament_begin(hero);
    app.tournament_win();
    app.tournament_loss();
    screen(app, dir, "tournament-5-eliminated", 20).await;
}
