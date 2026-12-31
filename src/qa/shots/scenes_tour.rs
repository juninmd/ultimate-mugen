use super::{find, stage};
use crate::app::{App, Mode};
use crate::gfx::{get_screen_data, next_frame, stats};
use std::time::Instant;

const SCENES: [(&str, &str); 16] = [
    ("clones", "Multi Shadow Clone Jutsu"),
    ("wave", "Kamehameha"),
    ("tenfold", "Kamehameha x10"),
    ("void", "Domain Expansion: Infinite Void"),
    ("sphere", "Genki Dama"),
    ("finger", "Rei Gun"),
    ("drill", "Makankosappo"),
    ("sacrifice", "Final Explosion"),
    ("golden", "Super Saiyan"),
    ("sparking", "Super Saiyan 2"),
    ("unbound", "Super Saiyan 3"),
    ("primal", "Super Saiyan 4"),
    ("divine", "Super Saiyan God"),
    ("azure", "Super Saiyan Blue"),
    ("instinct", "Ultra Instinct"),
    ("ego", "Ultra Ego"),
];
const BRANDED: (&str, &str) = ("branded", "Majin Pride");
const FIRST_ASCENT: usize = 8;
const CAST_STATE: i32 = 1000;
const FRAME: f32 = 1.0 / 60.0;

fn advance(app: &mut App, frames: usize) {
    for _ in 0..frames {
        if let Some(s) = app.session.as_mut() {
            s.update(FRAME, &mut app.c, &mut app.audio);
        }
    }
}

fn wanted() -> Vec<(&'static str, &'static str)> {
    let only = std::env::var("UME_SCENES").unwrap_or_default();
    SCENES
        .into_iter()
        .chain([BRANDED])
        .filter(|(id, _)| only.is_empty() || only.split(',').any(|pick| pick == *id))
        .collect()
}

async fn opened(app: &mut App, place: &str) -> bool {
    let id = std::env::var("UME_HERO").unwrap_or_else(|_| "kfm".into());
    let rival = std::env::var("UME_RIVAL").unwrap_or_else(|_| id.clone());
    app.mode = Mode::Watch;
    app.sel = (find(app, &id), find(app, &rival), stage(app, place));
    app.start_fight().await;
    let Some(s) = app.session.as_mut() else {
        return false;
    };
    s.pilots = vec![
        crate::session::Pilot::Human(0),
        crate::session::Pilot::Human(1),
    ];
    for _ in 0..240 {
        if app.session.as_ref().is_some_and(|s| s.m.round_state == 2) {
            break;
        }
        advance(app, 5);
    }
    advance(app, 20);
    true
}

fn rehearse(app: &mut App, name: &str) {
    let Some(s) = app.session.as_mut() else {
        return;
    };
    let def = s.m.fighters[0].def.clone();
    let ascends = SCENES
        .iter()
        .position(|(_, known)| *known == name)
        .is_none_or(|at| at >= FIRST_ASCENT);
    s.m.change_state(0, if ascends { 0 } else { CAST_STATE }, def);
    s.vfx.scenes.rehearse(&s.m, name);
}

async fn film(app: &mut App, dir: &str, id: &str) {
    let every: usize = std::env::var("UME_EVERY")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(18);
    let (mut frame, mut spent, mut vertices, mut worst) = (0, 0.0, 0, 0.0f32);
    while app.session.as_ref().is_some_and(|s| s.vfx.scenes.playing()) {
        let start = Instant::now();
        app.draw_session_only();
        let took = start.elapsed().as_secs_f32() * 1000.0;
        if frame % every == 0 {
            get_screen_data().export_png(&format!("{dir}/{id}-{frame:03}.png"));
        }
        next_frame().await;
        spent += took;
        worst = worst.max(took);
        vertices = vertices.max(stats().vertices as usize);
        advance(app, 1);
        frame += 1;
    }
    println!(
        "{id}: {frame} frames, draw {:.2} ms, worst {worst:.2} ms, {vertices} vertices",
        spent / frame.max(1) as f32
    );
}

async fn fought(app: &mut App, dir: &str) {
    let states = app
        .session
        .as_ref()
        .map_or(vec![], |s| s.vfx.scenes.known_states(&s.m.fighters[0]));
    let states = if std::env::var("UME_OWN").as_deref() == Ok("forms") {
        vec![]
    } else {
        states
    };
    for state in states {
        if let Some(s) = app.session.as_mut() {
            let def = s.m.fighters[0].def.clone();
            s.m.change_state(0, state, def);
        }
        advance(app, 2);
        film(app, dir, &format!("state{state}")).await;
        advance(app, 400);
    }
    let forms = app
        .session
        .as_ref()
        .map_or(0, |s| s.m.fighters[0].form_count());
    for form in 1..=forms {
        if let Some(s) = app.session.as_mut() {
            s.m.pause = None;
            let rest = s.m.fighters[0].def.clone();
            s.m.change_state(0, 0, rest);
            let f = &mut s.m.fighters[0];
            f.power = f.next_form_cost().unwrap_or(0.0);
            f.ctrl = true;
            println!(
                "form {form}: {} {}",
                s.m.try_transform(0),
                s.m.fighters[0].active_form_name()
            );
        }
        for _ in 0..12 {
            if !app.session.as_ref().is_some_and(|s| s.vfx.scenes.playing()) {
                advance(app, 1);
            }
        }
        film(app, dir, &format!("form{form}")).await;
        advance(app, 200);
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let place = std::env::var("UME_STAGE").unwrap_or_else(|_| "dojo".into());
    if !opened(app, &place).await {
        return;
    }
    if std::env::var("UME_OWN").is_ok() {
        return fought(app, dir).await;
    }
    for (id, name) in wanted() {
        rehearse(app, name);
        film(app, dir, id).await;
    }
}
