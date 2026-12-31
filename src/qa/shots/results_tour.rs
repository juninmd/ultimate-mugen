use super::{find, screen, stage};
use crate::app::{App, Mode, Screen};
use crate::player_card::{Bout, Record};

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Watch;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
    app.start_fight().await;
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..1500 {
            s.step_visual(c, audio);
        }
        s.m.fighters[1].life *= 0.3;
    }
    app.screen = Screen::Results { winner: 0, cur: 0 };
    screen(app, dir, "r1-results-stats", 30).await;
    let (date, seed, roster) = app.daily_key();
    let me = app.reg.chars[app.sel.0].id.clone();
    let mut record = Record {
        streak: 3,
        ..Record::default()
    };
    record.fighter_xp.insert(me.clone(), 30);
    let bout = Bout {
        won: true,
        fighter: me,
        best_combo: 9,
        life_pct: 90,
        seconds: 25,
        ..Bout::default()
    };
    app.last_reward = Some(record.apply_bout(&bout, "umf:shion", &date, seed, &roster));
    screen(app, dir, "r2-results-desafio", 30).await;
    app.last_reward = None;
    grid_presets(app, dir).await;
}

pub(crate) async fn grid_presets(app: &mut App, dir: &str) {
    app.mode = Mode::Cpu;
    let ids = ["kaname", "valdric", "akio", "kaito"];
    for preset in 0..crate::settings::GRID_PRESETS.len() {
        app.settings.grid = preset;
        app.screen = Screen::Select {
            cur: [find(app, ids[0]), find(app, ids[1])],
            picking: 0,
            picked: [None, None],
        };
        screen(app, dir, &format!("grid-{preset}"), 60).await;
    }
    app.settings.grid = 1;
    for sort in [0, 1] {
        app.settings.sort = sort;
        app.screen = Screen::Select {
            cur: [find(app, ids[0]), find(app, ids[1])],
            picking: 0,
            picked: [None, None],
        };
        screen(app, dir, &format!("sort-{sort}"), 60).await;
    }
    app.settings.sort = 0;
}
