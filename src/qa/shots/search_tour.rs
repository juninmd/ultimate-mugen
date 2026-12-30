use super::{find, screen};
use crate::app::{App, Mode, Screen};

pub(super) async fn run(app: &mut App, dir: &str) {
    app.mode = Mode::Cpu;
    let cur = [find(app, "kaito"), find(app, "shion")];
    app.screen = Screen::Select {
        cur,
        picking: 0,
        picked: [None, None],
    };
    app.set_select_filter(0);
    app.set_search_query("kaito", false);
    screen(app, dir, "search-grid-hit", 40).await;
    app.set_select_filter(2);
    screen(app, dir, "search-grid-empty", 40).await;
    app.set_search_query("kaito", true);
    screen(app, dir, "search-overlay-hit", 20).await;
    app.set_search_query("zzzz", true);
    screen(app, dir, "search-overlay-empty", 20).await;
    app.set_search_query("", false);
    app.set_select_filter(0);
}
