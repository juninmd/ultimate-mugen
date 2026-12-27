use crate::app::{App, Mode};
use crate::gfx::*;
use crate::session::{Pilot, Session};
use crate::shots::find;
use crate::story::STAGES;
use ume_engine::fighter::Fighter;
use ume_engine::input::k;

const HOLD: usize = 4000;
const UP: u32 = k::MOTION | k::LANE_UP;
const DOWN: u32 = k::MOTION | k::LANE_DOWN;

pub(super) async fn cap(app: &mut App, dir: &str, name: &str) {
    if let Some(s) = app.session.as_mut() {
        s.pilots[0] = Pilot::Human(0);
    }
    for pass in 0..2 {
        app.draw_session_only();
        app.story_hud();
        if pass == 1 {
            get_screen_data().export_png(&format!("{dir}/{name}.png"));
            println!("shot {name}");
        }
        next_frame().await;
    }
}

pub(super) fn play(app: &mut App, keys: &[(u32, usize)]) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    let bits: Vec<u32> = keys
        .iter()
        .flat_map(|&(key, ticks)| std::iter::repeat_n(key, ticks))
        .collect();
    let ticks = bits.len();
    s.pilots[0] = Pilot::Replay(bits, 0);
    for _ in 0..ticks {
        s.step_visual(c, audio);
    }
}

async fn film(app: &mut App, dir: &str, name: &str, keys: &[(u32, usize)]) {
    if std::env::var("UME_TOUR_BURST").is_err() {
        return play(app, keys);
    }
    let bits: Vec<u32> = keys
        .iter()
        .flat_map(|&(key, ticks)| std::iter::repeat_n(key, ticks))
        .collect();
    for (frame, pair) in bits.chunks(3).enumerate() {
        let run: Vec<(u32, usize)> = pair.iter().map(|&key| (key, 1)).collect();
        play(app, &run);
        if let Some(s) = app.session.as_mut() {
            s.pilots[0] = Pilot::Human(0);
        }
        app.draw_session_only();
        app.story_hud();
        get_screen_data().export_png(&format!("{dir}/{name}-{frame:03}.png"));
        next_frame().await;
    }
}

pub(super) fn hero(s: &mut Session) -> Option<&mut Fighter> {
    s.m.fighters
        .iter_mut()
        .find(|f| !f.is_helper && f.side == 0)
}

pub(super) async fn open(app: &mut App, stage: usize) {
    if let Some(run) = app.story.as_mut() {
        run.stage = stage;
        run.wave = 0;
    }
    app.story_resume();
    app.session = None;
    app.story_prepare_fight();
    app.start_fight().await;
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    for _ in 0..600 {
        if s.m.round_state == 2 {
            break;
        }
        s.step_visual(c, audio);
    }
    for pilot in s.pilots.iter_mut().skip(1) {
        *pilot = Pilot::Replay(vec![0; HOLD], 0);
    }
}

pub async fn run(app: &mut App, dir: &str) {
    let hero_name = std::env::var("UME_HERO").unwrap_or_else(|_| "kfm".into());
    let index = find(app, &hero_name);
    app.mode = Mode::Story;
    app.sel.0 = index;
    app.story_begin(index);
    for stage in 0..STAGES.len() {
        open(app, stage).await;
        play(app, &[(UP, 60)]);
        cap(app, dir, &format!("street-{}-top", stage + 1)).await;
        play(app, &[(DOWN, 60)]);
        cap(app, dir, &format!("street-{}-bottom", stage + 1)).await;
    }
    open(app, 0).await;
    let taps = [(UP, 3), (k::MOTION, 21)].repeat(3);
    film(app, dir, "walk-up", &taps).await;
    let taps = [(DOWN, 3), (k::MOTION, 21)].repeat(5);
    film(app, dir, "walk-down", &taps).await;
    film(
        app,
        dir,
        "jump",
        &[(k::MOTION | k::JUMP | k::R, 4), (k::MOTION | k::R, 44)],
    )
    .await;
    film(
        app,
        dir,
        "dodge",
        &[(k::MOTION | k::DODGE | k::LANE_UP, 4), (k::MOTION, 26)],
    )
    .await;
    if let Some(shooter) = app.session.as_mut().and_then(hero) {
        shooter.power = shooter.power_max;
        shooter.pos.x -= 60.0;
        shooter.facing = 1.0;
    }
    let quarter = [
        (k::MOTION | k::D, 3),
        (k::MOTION | k::D | k::R, 3),
        (k::MOTION | k::R, 3),
        (k::MOTION | k::R | k::X, 3),
    ];
    film(app, dir, "shot", &quarter).await;
    play(app, &[(k::MOTION, 24)]);
    cap(app, dir, "street-shot").await;
    film(app, dir, "shot-after", &[(k::MOTION, 40)]).await;
}
