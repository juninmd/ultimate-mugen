use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::modes::rivalry;
use crate::shots::{find, stage};

async fn export(dir: &str, name: &str) {
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

async fn settle(app: &mut App, frames: usize) {
    app.trans = 0.0;
    for _ in 0..frames {
        app.frame().await;
        next_frame().await;
    }
    app.trans = 0.0;
    app.frame().await;
}

fn place(app: &mut App, hero: &str, boss: &str, continues: u8, rival_won: bool) {
    let hero_idx = find(app, hero);
    let boss_idx = find(app, boss);
    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.sel = (hero_idx, boss_idx, stage(app, "volcano"));
    app.ending_shown = true;
    let mut run = ArcadeRun::at(vec![boss_idx; 3], 3).facing(Some(boss_idx));
    run.chronicle.continues = continues;
    run.chronicle.rival_won = rival_won;
    run.rivalry_done = if rival_won { Some(0) } else { None };
    app.arcade = Some(run);
}

pub async fn run(app: &mut App, dir: &str) {
    let _ = rivalry::note_outcome("kaito", "akio", true);
    let _ = rivalry::set_bond("kaito", "akio", rivalry::Bond::Respect);

    place(app, "kaito", "oboro", 0, true);
    app.screen = Screen::Cutscene { kind: 2, page: 4, t: 3.0 };
    settle(app, 40).await;
    export(dir, "arcade-ending-rival-callback").await;

    place(app, "kaito", "oboro", 0, true);
    app.screen = Screen::Cutscene { kind: 2, page: 5, t: 3.0 };
    settle(app, 40).await;
    export(dir, "arcade-ending-no-continue").await;

    place(app, "kaito", "oboro", 2, false);
    app.screen = Screen::Cutscene { kind: 2, page: 4, t: 3.0 };
    settle(app, 40).await;
    export(dir, "arcade-ending-with-continues").await;
}
