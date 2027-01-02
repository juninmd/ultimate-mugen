use super::{find, screen, stage};
use crate::app::arcade::frontline_dispatch::FRONTLINE_DISPATCH;
use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::i18n::Lang;

async fn place(app: &mut App, hero_id: &str, foe_id: &str, next_id: &str, index: usize, total: usize) {
    let hero = find(app, hero_id);
    let foe = find(app, foe_id);
    let next = find(app, next_id);
    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.replaying = None;
    app.ending_shown = false;
    app.sel = (hero, foe, stage(app, "dojo"));
    let mut ladder: Vec<usize> = (0..total).map(|_| next).collect();
    if total > 0 {
        ladder[index.min(total - 1)] = foe;
    }
    let mut run = ArcadeRun::new(ladder, None, None);
    run.index = index.min(total.saturating_sub(1));
    run.dispatch_rung = None;
    app.arcade = Some(run);
    app.screen = Screen::Cutscene {
        kind: FRONTLINE_DISPATCH,
        page: 0,
        t: 0.0,
    };
    app.trans = 0.0;
    app.frame().await;
    app.screen = Screen::Cutscene {
        kind: FRONTLINE_DISPATCH,
        page: 0,
        t: 0.9,
    };
}

pub async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.settings.lang = Lang::Pt;
    crate::i18n::set(Lang::Pt);

    place(app, "kaito", "bruno", "suzume", 2, 8).await;
    screen(app, dir, "after-frontline-dispatch-mid", 18).await;

    place(app, "kaito", "akio", "suzume", 6, 8).await;
    screen(app, dir, "after-frontline-dispatch-late", 18).await;

    place(app, "suzume", "shion", "kaito", 1, 6).await;
    screen(app, dir, "after-frontline-dispatch-early", 18).await;

    app.arcade = None;
}
