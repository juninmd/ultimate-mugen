use super::{find, screen};
use crate::app::{App, Mode, Screen};

const PAIRS: [(&str, &str); 2] = [("kaito", "garan"), ("kaname", "volta")];

pub(super) async fn run(app: &mut App, dir: &str) {
    app.mode = Mode::Cpu;
    for (n, (left, right)) in PAIRS.into_iter().enumerate() {
        app.sel = (find(app, left), find(app, right), 0);
        app.screen = Screen::Vs { t: 0.0, step: 0 };
        screen(app, dir, &format!("vs-{n}-early"), 30).await;
        screen(app, dir, &format!("vs-{n}-full"), 22).await;
    }
}
