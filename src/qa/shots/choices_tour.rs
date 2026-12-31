use super::cuts_tour::{frames, speak};
use super::{find, stage};
use crate::app::arcade::{fate::Mood, ArcadeRun};
use crate::app::cutscene::fate::{self, Pick};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::session::Pilot;

const SETTLE: usize = 45;
const READ: f32 = 9.0;
const STEPS: usize = 60;
const OPENING_TICKS: [usize; 2] = [70, 260];
const CROWD: usize = 8;
const RESCUE: [usize; 4] = [6, 20, 40, 100];

fn scene(app: &App) -> Option<(u8, usize)> {
    match app.screen {
        Screen::Cutscene { kind, page, .. } => Some((kind, page)),
        _ => None,
    }
}

async fn shoot(app: &mut App, dir: &str, name: &str) {
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

async fn told(app: &mut App, dir: &str, name: &str, kind: u8) -> bool {
    frames(app, SETTLE).await;
    for page in 0..4 {
        app.screen = Screen::Cutscene {
            kind,
            page,
            t: READ,
        };
        app.trans = 0.0;
        app.frame().await;
        if scene(app) != Some((kind, page)) {
            return scene(app).is_some_and(|(now, _)| now != kind)
                || !matches!(app.screen, Screen::Cutscene { .. });
        }
        get_screen_data().export_png(&format!("{dir}/{name}-{kind}-{page}.png"));
        println!("shot {name}-{kind}-{page}");
        next_frame().await;
    }
    false
}

fn answer(kind: u8, turn: usize, sits: bool) -> Option<Pick> {
    match kind {
        fate::VERDICT => Some(if turn == 1 { Pick::Seize } else { Pick::Spare }),
        fate::ANSWER => Some(Pick::Answer(
            [Mood::Provoked, Mood::Silent, Mood::Respected][turn % 3],
        )),
        fate::FORK => Some(Pick::Road(1)),
        fate::PACT => Some(Pick::Pact(sits)),
        fate::THRONE => Some(Pick::Throne(sits)),
        _ => None,
    }
}

async fn between_fights(app: &mut App, dir: &str, run: &str, turns: &mut [usize; 2], sits: bool) {
    for _ in 0..STEPS {
        let Some((kind, _)) = scene(app) else { return };
        let rung = app.arcade.as_ref().map_or(0, |run| run.index);
        let name = format!("{run}-{rung}");
        println!("{name}: scene {kind}");
        if fate::is(kind) || kind == 10 {
            if let Some(pick) = answer(
                kind,
                if kind == fate::VERDICT {
                    turns[0]
                } else {
                    turns[1]
                },
                sits,
            ) {
                frames(app, SETTLE).await;
                for page in 0..2 {
                    app.screen = Screen::Cutscene {
                        kind,
                        page,
                        t: READ,
                    };
                    shoot(app, dir, &format!("{name}-{kind}-{page}")).await;
                }
                turns[usize::from(kind != fate::VERDICT)] += 1;
                app.fate_picks(pick);
                continue;
            }
            if told(app, dir, &name, kind).await {
                continue;
            }
        }
        if kind == crate::app::cutscene::possession::POSSESSION {
            return println!("{name}: the possession begins");
        }
        app.cutscene_done(kind);
        if app.dreaming() {
            app.screen = Screen::Results { winner: 0, cur: 0 };
            app.frame().await;
        }
    }
}

fn advance(app: &mut App, ticks: usize) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    s.auto_skip_intro = true;
    (0..ticks).for_each(|_| s.step_visual(c, audio));
}

async fn fight_shot(app: &mut App, dir: &str, name: &str) {
    for pass in 0..2 {
        app.screen = Screen::Fight;
        app.draw_session_only();
        app.nemesis_overlay();
        app.fate_overlay();
        if pass == 1 {
            get_screen_data().export_png(&format!("{dir}/{name}.png"));
            println!("shot {name}");
        }
        next_frame().await;
    }
}

async fn opening(app: &mut App, dir: &str, name: &str) {
    app.screen = Screen::Vs { t: 1.6, step: 0 };
    frames(app, 20).await;
    shoot(app, dir, &format!("{name}-vs")).await;
    app.start_fight().await;
    let told = app.session.as_ref().map(|s| {
        s.m.fighters
            .iter()
            .filter(|f| !f.is_helper)
            .map(|f| {
                format!(
                    "{} life {:.0} attack {:.2} guard {:.2} power {:.0} shade {}",
                    f.def.id, f.life_max, f.attack_mul, f.defence_mul, f.power, f.possessed
                )
            })
            .collect::<Vec<_>>()
            .join(" | ")
    });
    println!("{name}: {}", told.unwrap_or_default());
    for ticks in OPENING_TICKS {
        advance(app, ticks);
        fight_shot(app, dir, &format!("{name}-fight-{ticks}")).await;
    }
}

async fn rescue(app: &mut App, dir: &str) {
    if let Some(s) = app.session.as_mut() {
        s.pilots[0] = Pilot::Replay(vec![0; 4000], 0);
        for f in s.m.fighters.iter_mut().filter(|f| f.side == 0) {
            f.life = 0.0;
        }
    }
    let mut now = 0;
    for at in RESCUE {
        advance(app, at - now);
        now = at;
        fight_shot(app, dir, &format!("rescue-{at:03}")).await;
    }
}

fn few_faces(app: &mut App, hero: usize) {
    let Some(rival) = (0..app.reg.chars.len()).find(|&i| i != hero) else {
        return;
    };
    app.ending_shown = false;
    app.arcade =
        Some(ArcadeRun::at([vec![rival; 8], vec![hero; 3]].concat(), 0).facing(Some(hero)));
}

async fn climb(app: &mut App, dir: &str, name: &str, sits: bool) {
    if std::env::var("UME_CHOICES").is_ok_and(|only| !only.split(',').any(|run| run == name)) {
        return;
    }
    let (hero, boss) = (
        app.sel.0,
        find(
            app,
            &std::env::var("UME_FINALE").unwrap_or_else(|_| "garan".into()),
        ),
    );
    if app.reg.chars.len() < CROWD {
        few_faces(app, hero);
    } else {
        app.arcade_climb(hero, None, Some(boss));
    }
    app.cutscene_done(0);
    let rungs = app.arcade.as_ref().map_or(0, |run| run.ladder.len());
    println!("{name}: {rungs} rungs");
    let mut turns = [0; 2];
    for rung in 0..rungs {
        app.team = None;
        app.session = None;
        let mood = app
            .arcade
            .as_ref()
            .is_some_and(|run| run.fate.mood.is_some_and(|(at, _)| at == rung));
        let first_boss = app.arcade_boss_phase() == 1;
        if mood || first_boss || app.meets_the_usurper() {
            opening(app, dir, &format!("{name}-{rung}")).await;
            if first_boss && !app.waiting_allies().is_empty() {
                rescue(app, dir).await;
            }
        }
        app.screen = Screen::Results { winner: 0, cur: 0 };
        app.frame().await;
        between_fights(app, dir, name, &mut turns, sits).await;
    }
}

pub async fn run(app: &mut App, dir: &str) {
    speak(app);
    app.mode = Mode::Arcade;
    app.team = None;
    app.sel = (super::comic_tour::chosen_hero(app), 0, stage(app, "dojo"));
    let kept = crate::usurper::Usurper::load();
    crate::usurper::Usurper::dethrone();
    climb(app, dir, "sworn", false).await;
    app.mode = Mode::Arcade;
    climb(app, dir, "crowned", true).await;
    println!("on the throne: {:?}", crate::usurper::Usurper::load());
    app.mode = Mode::Arcade;
    climb(app, dir, "again", false).await;
    println!("on the throne: {:?}", crate::usurper::Usurper::load());
    crate::usurper::Usurper::crown(&kept.map(|usurper| usurper.id).unwrap_or_default());
}
