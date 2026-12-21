use super::{find, screen};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use std::time::Instant;

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.screen = Screen::Menu { cur: 15 };
    screen(app, dir, "boss-menu", 40).await;
    app.mode = Mode::Boss;
    app.boss.squad = std::env::var("UME_BOSS_SQUAD").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    app.boss.daily = true;
    app.screen = Screen::ArenaSetup { row: 2 };
    screen(app, dir, "boss-setup", 2).await;

    let boss = std::env::var("UME_BOSS").map(|id| find(app, &id)).ok().or_else(|| app.daily_boss()).unwrap_or(0);
    app.team_pick = ["kaito", "lian", "suzume", "akio"].iter().map(|id| find(app, id)).filter(|&i| i != boss).take(app.boss.squad.min(4)).collect();
    app.team_pal = vec![1; app.team_pick.len()];
    app.team_n = app.team_pick.len();
    app.boss_launch(boss);
    let load = Instant::now();
    app.start_fight().await;
    println!("boss: load {:.0} ms · squad {} · boss {}", load.elapsed().as_secs_f64() * 1000.0, app.boss.squad, app.reg.chars[boss].name);
    {
        let App { session, c, audio, .. } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..900 {
            if s.m.round_state == 2 && s.m.fighters[0].ctrl {
                break;
            }
            s.step_visual(c, audio);
        }
    }
    screen(app, dir, "boss-start", 1).await;

    let (mut step, mut draw, mut worst) = (0.0f32, 0.0f32, 0.0f32);
    let frames = std::env::var("UME_BOSS_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(900);
    for _ in 0..frames {
        let t = Instant::now();
        {
            let App { session, c, audio, .. } = app;
            session.as_mut().unwrap().step_visual(c, audio);
        }
        let st = t.elapsed().as_secs_f32() * 1000.0;
        let t = Instant::now();
        app.draw_session_only();
        let dr = t.elapsed().as_secs_f32() * 1000.0;
        next_frame().await;
        step += st;
        draw += dr;
        worst = worst.max(st + dr);
    }
    let atlas = stats();
    println!("boss: atlas rgba {:.0}% index {:.0}% · resets {} · up {:.0} KB/frame", atlas.rgba_fill * 100.0, atlas.index_fill * 100.0, atlas.rgba_resets, atlas.upload_kb);
    let s = app.session.as_ref().unwrap();
    let b = s.m.boss_index().map(|i| &s.m.fighters[i]);
    println!(
        "boss: {} frames · step avg {:.2} ms · draw avg {:.2} ms · worst {:.1} ms · fighters {} · squad alive {} · boss life {:.0}/{:.0} · power {:.0}/{:.0} · map {:.0} px · round {}",
        frames,
        step / frames as f32,
        draw / frames as f32,
        worst,
        s.m.roots().count(),
        s.m.roots().filter(|f| f.side == 0 && f.alive).count(),
        b.map_or(0.0, |f| f.life),
        b.map_or(0.0, |f| f.life_max),
        b.map_or(0.0, |f| f.power),
        b.map_or(0.0, |f| f.power_max),
        s.m.arena_half * 2.0,
        s.m.round_state
    );
    screen(app, dir, "boss-fight", 1).await;
}
