use super::{find, frames, screen};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::session::Pilot;
use std::time::Instant;
use ume_engine::ai::Ai;

fn env(name: &str, or: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| or.into())
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.screen = Screen::Menu {
        cur: crate::app::arena3d::SLOT,
    };
    screen(app, dir, "arena3d-menu", 40).await;
    app.open_arena3d();
    screen(app, dir, "arena3d-select", 50).await;
    let pair = [
        env("UME_ARENA3D_P1", "alvor"),
        env("UME_ARENA3D_P2", "vespera"),
    ]
    .map(|id| find(app, &id));
    println!(
        "arena3d: {} x {}",
        app.reg.chars[pair[0]].id, app.reg.chars[pair[1]].id
    );
    app.sel = (pair[0], pair[1], app.sel.2);
    app.mode = Mode::Arena3d;
    app.ring_side_view = env("UME_ARENA3D_CAMERA", "behind") == "side";
    app.start_fight().await;
    if let Some(s) = app.session.as_mut() {
        s.pilots[0] = Pilot::Cpu(Ai::new(8, 5));
        s.m.rng = env("UME_ARENA3D_SEED", "7").parse().unwrap_or(7);
    }
    let every: usize = env("UME_ARENA3D_EVERY", "60").parse().unwrap_or(60).max(1);
    let last: usize = env("UME_ARENA3D_FRAMES", "900").parse().unwrap_or(900);
    let swap: usize = env("UME_ARENA3D_SWAP", "0").parse().unwrap_or(0);
    let (mut spent, mut worst) = (0.0f32, 0.0f32);
    for frame in 1..=last {
        let start = Instant::now();
        app.frame().await;
        let ms = start.elapsed().as_secs_f32() * 1000.0;
        (spent, worst) = (spent + ms, worst.max(ms));
        if swap > 0 && frame % swap == 0 {
            if let Some(s) = app.session.as_mut() {
                s.r.ring.swap_camera();
            }
        }
        if frame % every == 0 {
            get_screen_data().export_png(&format!("{dir}/arena3d-fight-{frame:04}.png"));
        }
        next_frame().await;
    }
    println!(
        "arena3d: {last} frames, app {:.2} ms, worst {worst:.2} ms",
        spent / last as f32
    );
    frames(app, 1).await;
}
