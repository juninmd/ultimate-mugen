use super::cuts_tour::{frames, speak};
use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::{find, stage};

const PLAYED_TICKS: usize = 420;
const FALL_TICKS: usize = 900;

pub(super) fn kind(app: &App) -> u8 {
    match app.screen {
        Screen::Cutscene { kind, .. } => kind,
        _ => 0,
    }
}

pub(super) async fn shoot(app: &mut App, dir: &str, name: &str) {
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

pub(super) async fn scene(app: &mut App, dir: &str, expected: u8, pages: usize) {
    assert_eq!(kind(app), expected, "the arcade reached another scene");
    frames(app, 45).await;
    for page in 0..pages {
        app.screen = Screen::Cutscene {
            kind: expected,
            page,
            t: 3.0,
        };
        shoot(app, dir, &format!("scene-{expected}-{page}")).await;
    }
    app.cutscene_done(expected);
}

pub(super) async fn win(app: &mut App, dir: &str, name: &str, ticks: usize) {
    app.start_fight().await;
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    s.auto_skip_intro = true;
    for _ in 0..ticks {
        s.step_visual(c, audio);
    }
    let roster: Vec<_> =
        s.m.fighters
            .iter()
            .filter(|f| !f.is_helper)
            .map(|f| {
                format!(
                    "{}{} life {} bars {} form {}",
                    f.def.id,
                    if f.possessed { "*" } else { "" },
                    f.life_max,
                    f.life_bars,
                    f.form
                )
            })
            .collect();
    println!("fight {name}: {}", roster.join(" | "));
    app.screen = Screen::Fight;
    shoot(app, dir, name).await;
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    for _ in 0..FALL_TICKS {
        for f in
            s.m.fighters
                .iter_mut()
                .filter(|f| f.side == 1 && s.m.round_state == 2)
        {
            f.life = 0.0;
        }
        s.step_visual(c, audio);
    }
    app.session = None;
    app.screen = Screen::Results { winner: 0, cur: 0 };
    app.frame().await;
}

pub async fn run(app: &mut App, dir: &str) {
    speak(app);
    let boss = find(app, crate::boss::FINAL_BOSSES[0]);
    let hero = super::comic_tour::chosen_hero(app);
    app.mode = Mode::Arcade;
    app.sel = (hero, boss, stage(app, "volcano"));
    app.team = None;
    app.arcade = Some(
        ArcadeRun::at(vec![boss; crate::boss::phases(&app.reg.chars[boss].id)], 0)
            .facing(Some(boss)),
    );
    if let Ok(ally) = std::env::var("UME_ALLY") {
        let ally = find(app, &ally);
        app.answer_ally(Some(ally));
    }
    app.screen = Screen::Results { winner: 0, cur: 0 };
    app.frame().await;
    scene(app, dir, 16, 5).await;
    frames(app, 45).await;
    shoot(app, dir, "pick").await;
    let candidates = app.ally_candidates();
    assert!(!candidates.contains(&hero) && !candidates.contains(&boss));
    app.answer_champion(candidates[1]);
    scene(app, dir, 18, 3).await;
    frames(app, 40).await;
    shoot(app, dir, "versus").await;
    win(app, dir, "puppet", PLAYED_TICKS).await;
    scene(app, dir, 19, 5).await;
    win(app, dir, "together", PLAYED_TICKS).await;
    scene(app, dir, 20, 3).await;
    assert_eq!(
        (app.sel.0, app.team.is_some(), kind(app)),
        (hero, std::env::var("UME_ALLY").is_ok(), 4),
        "the hero is back for the last phase"
    );
}
