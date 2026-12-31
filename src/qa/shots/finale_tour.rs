use crate::app::arcade::{Ally, ArcadeRun, BOSS_PICK};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::{find, stage};

struct Scene {
    name: &'static str,
    kind: u8,
    page: usize,
    at: f32,
    rung: usize,
}

const fn scene(name: &'static str, kind: u8, page: usize, at: f32, rung: usize) -> Scene {
    Scene {
        name,
        kind,
        page,
        at,
        rung,
    }
}

const OBORO: [Scene; 22] = [
    scene("prologue-gate", 0, 0, 3.5, 0),
    scene("prologue-shadow", 0, 1, 3.5, 0),
    scene("prologue-hero", 0, 2, 4.0, 0),
    scene("arrival", 1, 0, 4.0, 0),
    scene("throne", 1, 1, 3.0, 0),
    scene("oath", 1, 3, 3.0, 0),
    scene("face-off", 1, 4, 4.0, 0),
    scene("pick", 8, 3, 3.0, 0),
    scene("ally-arrives", 7, 0, 3.4, 0),
    scene("ally-speaks", 7, 1, 3.0, 0),
    scene("ally-ready", 7, 2, 4.0, 0),
    scene("sun-kneel", 3, 1, 3.0, 1),
    scene("sun-morph", 3, 2, 1.7, 1),
    scene("sun-form", 3, 3, 2.5, 1),
    scene("void-clash", 4, 0, 1.3, 2),
    scene("void-morph", 4, 3, 1.8, 2),
    scene("void-form", 4, 4, 2.5, 2),
    scene("fall-strike", 5, 0, 0.85, 2),
    scene("fall-shards", 5, 3, 2.0, 2),
    scene("fall-dawn", 5, 5, 3.0, 2),
    scene("ending-quote", 2, 1, 3.0, 2),
    scene("ending-walk", 2, 3, 6.0, 2),
];
const OTHERS: [Scene; 9] = [
    scene("prologue-hero", 0, 2, 4.0, 0),
    scene("arrival", 1, 0, 4.0, 0),
    scene("throne", 1, 1, 3.0, 0),
    scene("face-off", 1, 4, 4.0, 0),
    scene("pick", 8, 0, 3.0, 0),
    scene("fall-strike", 5, 0, 0.85, 0),
    scene("fall-shards", 5, 3, 2.0, 0),
    scene("fall-dawn", 5, 5, 3.0, 0),
    scene("ending-walk", 2, 3, 6.0, 0),
];

pub(super) async fn export(dir: &str, name: &str) {
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

pub(super) fn place(app: &mut App, boss: usize, rung: usize, rungs: usize, ally: Option<usize>) {
    let hero = find(app, "kaito");
    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.sel = (hero, boss, stage(app, "volcano"));
    app.ending_shown = false;
    app.arcade = Some(ArcadeRun::at(vec![boss; rungs], rung).facing(Some(boss)));
    if ally.is_some() {
        app.answer_ally(ally);
    }
}

async fn fight(app: &mut App, dir: &str, name: &str, round: i32) {
    app.start_fight().await;
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    if round > 1 {
        s.m.wins = [round - 1, 0];
        s.m.round_no = round;
        s.m.start_round();
    }
    for _ in 0..700 {
        if s.m.round_state == 2 && s.m.fighters[1].ctrl {
            break;
        }
        s.step_visual(c, audio);
    }
    for _ in 0..50 {
        s.step_visual(c, audio);
    }
    app.draw_session_only();
    next_frame().await;
    app.draw_session_only();
    export(dir, name).await;
}

async fn boss_choice(app: &mut App, dir: &str) {
    let (hero, mate) = (find(app, "kaito"), find(app, "suzume"));
    app.mode = Mode::Arcade;
    app.session = None;
    for (name, mate) in [("choice", None), ("choice-coop", Some(mate))] {
        let pages = app.final_bosses(hero, mate).len();
        for cursor in 0..pages {
            app.arcade_start(hero, mate);
            app.screen = Screen::Cutscene {
                kind: BOSS_PICK,
                page: cursor,
                t: 3.0,
            };
            app.trans = 0.0;
            for _ in 0..40 {
                app.frame().await;
                next_frame().await;
            }
            app.trans = 0.0;
            app.frame().await;
            export(dir, &format!("{name}-{cursor}")).await;
        }
    }
}

async fn story_rival(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    let rival = find(app, "akio");
    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.sel = (hero, rival, stage(app, "dojo"));
    app.ending_shown = false;
    app.arcade = Some(ArcadeRun::new(vec![rival], None, None).facing(None));
    app.screen = Screen::Cutscene {
        kind: 10,
        page: 1,
        t: 3.0,
    };
    app.trans = 0.0;
    for _ in 0..40 {
        app.frame().await;
        next_frame().await;
    }
    app.screen = Screen::Cutscene {
        kind: 10,
        page: 1,
        t: 3.0,
    };
    app.trans = 0.0;
    app.frame().await;
    export(dir, "story-rival-kaito-akio").await;
}

pub async fn run(app: &mut App, dir: &str) {
    let only = std::env::var("UME_FINALE").unwrap_or_default();
    if let Some(boss) = super::ordeal_tour::boss_of(&only) {
        return super::ordeal_tour::run(app, dir, &only, boss).await;
    }
    if only == "story" {
        return story_rival(app, dir).await;
    }
    if only.is_empty() || only == "choice" {
        boss_choice(app, dir).await;
    }
    let ally = find(app, "suzume");
    for boss in crate::boss::FINAL_BOSSES {
        if !only.is_empty() && only != boss {
            continue;
        }
        let index = find(app, boss);
        let rungs = crate::boss::phases(boss);
        let scenes: &[Scene] = if rungs >= 3 { &OBORO[..] } else { &OTHERS[..] };
        for s in scenes {
            place(
                app,
                index,
                s.rung.min(rungs - 1),
                rungs,
                (s.kind != 8 && s.kind != 0).then_some(ally),
            );
            if s.kind == 8 {
                if let Some(run) = app.arcade.as_mut() {
                    run.ally = Ally::Unasked;
                }
            }
            app.screen = Screen::Cutscene {
                kind: s.kind,
                page: s.page,
                t: s.at,
            };
            app.trans = 0.0;
            for _ in 0..40 {
                app.frame().await;
                next_frame().await;
            }
            app.screen = Screen::Cutscene {
                kind: s.kind,
                page: s.page,
                t: s.at,
            };
            app.trans = 0.0;
            app.frame().await;
            export(dir, &format!("{boss}-{}", s.name)).await;
        }
        for rung in 0..rungs {
            for ally in [None, Some(ally)] {
                place(app, index, rung, rungs, ally);
                fight(
                    app,
                    dir,
                    &format!(
                        "{boss}-fight{}{}",
                        rung + 1,
                        if ally.is_some() { "-ally" } else { "" }
                    ),
                    1,
                )
                .await;
            }
        }
        place(app, index, 0, rungs, None);
        fight(app, dir, &format!("{boss}-round2"), 2).await;
    }
}
