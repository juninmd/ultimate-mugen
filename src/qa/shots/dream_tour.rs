use super::cuts_tour::{frames, speak};
use super::possession_tour::{kind, scene, shoot, win};
use crate::app::arcade::ArcadeRun;
use crate::app::cutscene::interlude::{DAWN, NIGHTMARE, WATCH};
use crate::app::{App, Mode, Screen};
use crate::shots::{find, stage};

const RIVALS: usize = 8;
const OPENING_TICKS: usize = 130;

pub async fn run(app: &mut App, dir: &str) {
    speak(app);
    super::movelist_tour::import(app);
    let boss = find(
        app,
        &std::env::var("UME_FINALE").unwrap_or_else(|_| crate::boss::FINAL_BOSSES[0].into()),
    );
    let hero = super::comic_tour::chosen_hero(app);
    let foe = (0..app.reg.chars.len())
        .find(|&i| i != hero && i != boss)
        .unwrap_or(boss);
    app.mode = Mode::Arcade;
    app.sel = (hero, foe, stage(app, "dojo"));
    app.team = None;
    let ladder = [
        vec![foe; RIVALS],
        vec![boss; crate::boss::phases(&app.reg.chars[boss].id)],
    ]
    .concat();
    let mut run = ArcadeRun::at(ladder, RIVALS / 2).facing(Some(boss));
    run.told = WATCH;
    app.arcade = Some(run);
    assert!(app.tells_an_interlude(RIVALS / 2));
    scene(app, dir, NIGHTMARE, 4).await;
    assert!(app.dreaming() && app.sel.1 == hero);
    frames(app, 40).await;
    shoot(app, dir, "versus").await;
    win(app, dir, "nightmare", OPENING_TICKS).await;
    scene(app, dir, DAWN, 3).await;
    assert!(!app.dreaming() && app.sel.1 == foe && kind(app) != NIGHTMARE);
    assert_eq!(
        app.arcade.as_ref().map(|run| run.index),
        Some(RIVALS / 2),
        "the dream takes no rung of the climb"
    );
    app.screen = Screen::Vs { t: 0.0, step: 0 };
    frames(app, 60).await;
    shoot(app, dir, "after").await;
}
