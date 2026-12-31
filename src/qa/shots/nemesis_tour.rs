use super::comic_tour::{chosen_hero, win};
use super::{find, stage, street_tour};
use crate::app::arcade::{ArcadeRun, Hunt};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::nemesis::{How, Memory};
use crate::session::Pilot;
use ume_engine::ai::Ai;
use ume_engine::matchs::{GrudgeRule, TECHNIQUES};

const SPACED: f32 = 62.0;
const RUNG: usize = 4;
const SETTLE: usize = 40;
const READ: f32 = 6.0;
const OPENING: usize = 400;
const LIMIT: usize = 5000;
const WINDUP: [usize; 4] = [14, 36, 58, 84];

fn wants(part: &str) -> bool {
    std::env::var("UME_NEMESIS").map_or(true, |only| only.split(',').any(|name| name == part))
}

fn step(app: &mut App, ticks: usize) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    (0..ticks).for_each(|_| s.step_visual(c, audio));
}

async fn page(app: &mut App, dir: &str, name: &str, at: f32) {
    let Screen::Cutscene { kind, .. } = app.screen else {
        return println!("no page for {name}");
    };
    for pass in 0..SETTLE {
        app.screen = Screen::Cutscene {
            kind,
            page: 0,
            t: at,
        };
        app.trans = 0.0;
        app.frame().await;
        if pass + 1 == SETTLE {
            get_screen_data().export_png(&format!("{dir}/{name}.png"));
            println!("shot {name}");
        }
        next_frame().await;
    }
}

async fn fight_shot(app: &mut App, dir: &str, name: &str) {
    for pass in 0..2 {
        app.screen = Screen::Fight;
        app.draw_session_only();
        if app.mode == Mode::Story {
            app.story_hud();
        }
        app.nemesis_overlay();
        if pass == 1 {
            get_screen_data().export_png(&format!("{dir}/{name}.png"));
            println!("shot {name}");
        }
        next_frame().await;
    }
}

fn remembered(app: &App, how: How) -> Memory {
    let hero = crate::registry::short_name(&app.reg.chars[app.sel.0].name).to_string();
    Memory {
        hero,
        hero_id: app.player_char_id(),
        place: app.fight_stage_name().to_string(),
        how,
        seconds: 41,
    }
}

fn born(app: &mut App, foe: usize, defeats: usize) {
    let (id, name) = (
        app.reg.chars[foe].id.clone(),
        app.reg.chars[foe].name.clone(),
    );
    for _ in 0..defeats {
        let memory = remembered(app, How::Fair);
        app.nemesis
            .kept
            .beaten_by(id.strip_prefix("umf:").unwrap_or(&id), &name, memory);
    }
}

fn ladder(app: &mut App, hero: usize, foe: usize) {
    app.mode = Mode::Arcade;
    app.team = None;
    app.sel = (hero, foe, stage(app, "dojo"));
    app.arcade = Some(ArcadeRun::at(vec![foe; RUNG * 2], RUNG));
}

async fn lose(app: &mut App) {
    app.start_fight().await;
    if let Some(s) = app.session.as_mut() {
        s.pilots[0] = Pilot::Replay(vec![0; LIMIT * 2], 0);
        s.pilots[1] = Pilot::Cpu(Ai::new(7, 7));
    }
    for _ in 0..LIMIT {
        step(app, 1);
        app.journey_watch();
        if app.session.as_ref().is_some_and(|s| s.m.match_over) {
            break;
        }
    }
}

async fn arcade(app: &mut App, dir: &str, hero: usize, foe: usize) {
    ladder(app, hero, foe);
    for (round, name) in [(1, "rise-born"), (2, "rise-stronger")] {
        lose(app).await;
        println!("defeat {round}: rose {}", app.nemesis_settles(1));
        if round == 1 {
            for at in [0.35, 0.7] {
                page(app, dir, &format!("{name}-at-{at}"), at).await;
            }
        }
        page(app, dir, name, READ).await;
        app.arcade = Some(ArcadeRun::at(vec![foe; RUNG * 2], RUNG));
    }
}

async fn ambush(app: &mut App, dir: &str, hero: usize, foe: usize) {
    ladder(app, hero, foe);
    if app.nemesis.kept.list.is_empty() {
        born(app, foe, 2);
    }
    if let Some(run) = app.arcade.as_mut() {
        run.hunt = Some(Hunt {
            foe,
            at: RUNG,
            rule: GrudgeRule::new(0, 2),
            waiting: false,
        });
    }
    println!("stepped in: {}", app.nemesis_steps_in(false));
    for at in [0.45, READ] {
        page(app, dir, &format!("ambush-at-{at}"), at).await;
    }
}

async fn revenge(app: &mut App, dir: &str) {
    win(app).await;
    app.start_fight().await;
    let foe = app.sel.1;
    if let Some(run) = app.arcade.as_mut() {
        run.ladder[RUNG + 1] = usize::from(foe == 0);
        run.hunt = Some(Hunt {
            foe,
            at: RUNG,
            rule: GrudgeRule::new(0, 2),
            waiting: false,
        });
    }
    println!("settled: {}", app.nemesis_settles(0));
    page(app, dir, "revenge", READ).await;
}

async fn moves(app: &mut App, dir: &str, hero: usize, foe: usize) {
    ladder(app, hero, foe);
    if app.nemesis.kept.list.is_empty() {
        born(app, foe, 3);
    }
    for (first, technique) in TECHNIQUES.iter().enumerate() {
        app.arcade = None;
        app.start_fight().await;
        step(app, OPENING);
        let Some(s) = app.session.as_mut() else {
            return;
        };
        s.pilots = [
            Pilot::Replay(vec![0; LIMIT], 0),
            Pilot::Replay(vec![0; LIMIT], 0),
        ]
        .into_iter()
        .chain(s.pilots.drain(2..))
        .collect();
        let rival = s.m.root_indices()[1];
        s.m.fighters[rival].pos.x = SPACED;
        let hero = s.m.root_indices()[0];
        s.m.fighters[hero].pos.x = -SPACED;
        s.m.fighters[rival].life *= if first == 3 { 0.25 } else { 1.0 };
        s.m.bear_grudge(rival, GrudgeRule::new(first as u8, 1));
        for _ in 0..LIMIT {
            step(app, 1);
            if app
                .session
                .as_ref()
                .is_some_and(|s| s.m.grudge.is_some_and(|grudge| grudge.winding.is_some()))
            {
                break;
            }
        }
        let mut now = 0;
        for at in WINDUP {
            step(app, at - now);
            now = at;
            fight_shot(
                app,
                dir,
                &format!("move-{technique:?}-{at:02}").to_lowercase(),
            )
            .await;
        }
    }
}

async fn faces(app: &mut App, dir: &str, hero: usize) {
    for foe in 0..app.reg.chars.len() {
        ladder(app, hero, foe);
        app.nemesis.kept.list.clear();
        born(app, foe, 1 + foe % 4);
        if let Some(run) = app.arcade.as_mut() {
            run.hunt = Some(Hunt {
                foe,
                at: RUNG,
                rule: GrudgeRule::new(0, 2),
                waiting: false,
            });
        }
        app.nemesis_steps_in(false);
        let name = app.reg.chars[foe].id.replace([':', '/'], "-");
        page(app, dir, &format!("ambush-{name}"), READ).await;
        app.screen = crate::app::nemesis::RISE_PAGE;
        page(app, dir, &format!("face-{name}"), READ).await;
    }
    app.nemesis.kept.list.clear();
}

async fn street(app: &mut App, dir: &str, hero: usize, foe: usize) {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    app.nemesis.kept.list.clear();
    app.story_begin(hero);
    born(app, foe, 2);
    street_tour::open(app, 0).await;
    let Some(seen) = (0..12).find_map(|_| {
        let run = app.story.as_mut()?;
        run.wave = (run.wave + 1) % run.stage_wave_count();
        if run.wave == 0 {
            run.stage += 1;
        }
        let run = run.clone();
        app.nemesis_on_the_street(&run)
            .map(|_| (run.stage, run.wave))
    }) else {
        println!("no corner picked");
        return;
    };
    println!("corner {seen:?}");
    app.story_resume();
    app.session = None;
    app.story_prepare_fight();
    app.start_fight().await;
    for (ticks, name) in [
        (90, "street-arrives"),
        (150, "street-fight"),
        (500, "street-later"),
    ] {
        step(app, ticks);
        fight_shot(app, dir, name).await;
    }
    if let Some(s) = app.session.as_mut() {
        let i = s.m.grudge_index().unwrap_or(1);
        s.m.fighters[i].alive = false;
    }
    app.journey_watch();
    println!("fell: {}", app.nemesis_falls_in_the_street());
    page(app, dir, "street-revenge", READ).await;
}

pub async fn run(app: &mut App, dir: &str) {
    if let Ok(code) = std::env::var("UME_LANG") {
        app.settings.lang = crate::i18n::Lang::from_code(&code);
        crate::i18n::set(app.settings.lang);
    }
    let hero = chosen_hero(app);
    let foe = find(
        app,
        &std::env::var("UME_FOE").unwrap_or_else(|_| "kfm".into()),
    );
    let kept = std::mem::take(&mut app.nemesis.kept);
    if wants("faces") {
        faces(app, dir, hero).await;
    }
    if wants("arcade") {
        arcade(app, dir, hero, foe).await;
    }
    if wants("ambush") {
        ambush(app, dir, hero, foe).await;
    }
    if wants("moves") {
        moves(app, dir, hero, foe).await;
    }
    if wants("revenge") {
        ambush(app, dir, hero, foe).await;
        revenge(app, dir).await;
    }
    if wants("street") {
        street(app, dir, hero, foe).await;
    }
    app.nemesis.kept = kept;
    app.nemesis.kept.save();
}
