use super::{frames, screen};
use crate::app::{App, Screen};
use crate::gfx::*;
use std::time::Instant;
use ume_engine::input::k;

const MOVES: [u32; 8] = [k::X, k::X, k::X, k::Y, k::B, k::Z, k::X, k::D2];

fn play(frame: usize) -> u32 {
    let walk = if frame % 60 < 34 { k::U } else { k::R };
    let act = if frame % 9 < 3 { MOVES[frame / 9 % MOVES.len()] } else { 0 };
    let guard = if frame % 140 > 120 { k::C } else { 0 };
    walk | act | guard
}

fn over(app: &App) -> bool {
    app.arena3d.show.as_ref().is_none_or(|show| show.bout.champion.is_some())
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.screen = Screen::Menu { cur: crate::app::arena3d::SLOT };
    screen(app, dir, "arena3d-menu", 40).await;
    app.open_arena3d();
    screen(app, dir, "arena3d-setup", 50).await;
    app.c.press_nav(crate::controls::nav::OK);
    frames(app, 30).await;
    screen(app, dir, "arena3d-entrance", 1).await;
    let every = std::env::var("UME_ARENA3D_EVERY").ok().and_then(|v| v.parse::<usize>().ok()).filter(|n| *n > 0).unwrap_or(45);
    let (mut drawn, mut spent, mut worst) = (0, 0.0f32, 0.0f32);
    for frame in 0..6000 {
        app.c.touch.macro_q[0].push_back(play(frame) | if frame % 160 == 159 { k::T } else { 0 });
        let start = Instant::now();
        app.frame().await;
        let ms = start.elapsed().as_secs_f32() * 1000.0;
        (drawn, spent, worst) = (drawn + 1, spent + ms, worst.max(ms));
        if frame % every == every - 1 {
            get_screen_data().export_png(&format!("{dir}/arena3d-fight-{frame:04}.png"));
        }
        next_frame().await;
        if over(app) {
            break;
        }
    }
    println!("arena3d: {drawn} frames, app {:.2} ms, worst {worst:.2} ms", spent / drawn as f32);
    screen(app, dir, "arena3d-result", 90).await;
}
