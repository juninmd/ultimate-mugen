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
    let (date, seed, roster) = app.daily_key();
    let me = app.reg.chars[app.sel.0].id.clone();
    let mut record = Record {
        streak: 2,
        ..Record::default()
    };
    record.fighter_xp.insert(me.clone(), 235);
    let bout = Bout {
        won: true,
        fighter: me.clone(),
        best_combo: 7,
        life_pct: 72,
        seconds: 34,
        ..Bout::default()
    };
    app.last_reward = Some(record.apply_bout(&bout, "umf:shion", &date, seed, &roster));
    app.player = record;
    app.screen = Screen::Results { winner: 0, cur: 0 };
    screen(app, dir, "mastery-results-title", 30).await;

    let mut record2 = Record::default();
    record2.fighter_xp.insert(me.clone(), 11990);
    let bout2 = Bout {
        won: true,
        fighter: me,
        best_combo: 12,
        life_pct: 88,
        seconds: 28,
        ..Bout::default()
    };
    app.last_reward = Some(record2.apply_bout(&bout2, "umf:shion", &date, seed, &roster));
    app.player = record2;
    app.screen = Screen::Results { winner: 0, cur: 0 };
    screen(app, dir, "mastery-results-legend", 30).await;
}
