use super::{find, screen};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use std::time::Instant;

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.screen = Screen::Menu { cur: 15 };
    screen(app, dir, "boss-menu", 40).await;
    app.mode = Mode::Boss;
    app.boss.squad = std::env::var("UME_BOSS_SQUAD")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    app.boss.daily = true;
    let own = std::env::var("UME_BOSS_PICKS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(app.boss.squad);
    app.boss.choose_picks(own);
    app.screen = Screen::ArenaSetup { row: 3 };
    screen(app, dir, "boss-setup", 40).await;

    let boss = std::env::var("UME_BOSS")
        .map(|id| find(app, &id))
        .ok()
        .or_else(|| app.daily_boss())
        .unwrap_or(0);
    let lead = find(app, "kaito");
    let mates = app
        .boss_pool()
        .into_iter()
        .filter(|&i| i != lead && i != boss);
    let roster: Vec<usize> = std::iter::once(lead).chain(mates).collect();
    let picks: Vec<usize> = roster
        .iter()
        .copied()
        .cycle()
        .take(app.boss.picks())
        .collect();
    app.boss_begin_pick();
    app.team_pick = picks[..picks.len() / 2].to_vec();
    screen(app, dir, "boss-select", 40).await;
    app.team_pal = vec![1; picks.len()];
    app.team_pick = picks;
    app.boss_launch(boss);
    let load = Instant::now();
    app.start_fight().await;
    println!(
        "boss: load {:.0} ms · squad {} · boss {}",
        load.elapsed().as_secs_f64() * 1000.0,
        app.boss.squad,
        app.reg.chars[boss].name
    );
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..900 {
            if s.m.round_state == 2 && s.m.fighters[0].ctrl {
                break;
            }
            s.step_visual(c, audio);
        }
    }
    screen(app, dir, "boss-start", 1).await;
    if std::env::var("UME_BOSS_BEAN").is_ok() {
        bean_shots(app, dir).await;
        return;
    }
    if std::env::var("UME_BOSS_STUN").is_ok() {
        stun_shot(app, dir).await;
        return;
    }
    if let Some(ratio) = std::env::var("UME_BOSS_LIFE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        phase_shot(app, dir, ratio).await;
        return;
    }

    let (mut step, mut draw, mut worst) = (0.0f32, 0.0f32, 0.0f32);
    let mut stunned = 0usize;
    let frames = std::env::var("UME_BOSS_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(900);
    for _ in 0..frames {
        let t = Instant::now();
        {
            let App {
                session, c, audio, ..
            } = app;
            session.as_mut().unwrap().step_visual(c, audio);
        }
        let st = t.elapsed().as_secs_f32() * 1000.0;
        let t = Instant::now();
        app.draw_session_only();
        let dr = t.elapsed().as_secs_f32() * 1000.0;
        next_frame().await;
        stunned += usize::from(
            app.session
                .as_ref()
                .is_some_and(|s| s.m.boss.is_some_and(|rules| rules.stunned())),
        );
        step += st;
        draw += dr;
        worst = worst.max(st + dr);
    }
    let atlas = stats();
    println!(
        "boss: atlas rgba {:.0}% index {:.0}% · resets {} · up {:.0} KB/frame",
        atlas.rgba_fill * 100.0,
        atlas.index_fill * 100.0,
        atlas.rgba_resets,
        atlas.upload_kb
    );
    let s = app.session.as_ref().unwrap();
    let b = s.m.boss_index().map(|i| &s.m.fighters[i]);
    println!(
        "boss: {} frames · step avg {:.2} ms · draw avg {:.2} ms · worst {:.1} ms · fighters {} · squad alive {} · boss life {:.0}/{:.0} · power {:.0}/{:.0} · bars {} · stunned {} frames · map {:.0} px · round {}",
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
        s.m.boss.map_or(0, |rules| rules.bars),
        stunned,
        s.m.arena_half * 2.0,
        s.m.round_state
    );
    screen(app, dir, "boss-fight", 1).await;
    if std::env::var("UME_BOSS_RECORD").is_ok() {
        record_shots(app, dir).await;
    }
}

async fn record_shots(app: &mut App, dir: &str) {
    let (date, seed, roster) = app.daily_key();
    let boss = app
        .daily_boss()
        .map(|i| app.reg.chars[i].id.clone())
        .unwrap_or_default();
    let me = app.reg.chars[find(app, "kaito")].id.clone();
    let mut record = crate::player_card::Record::default();
    let bout = crate::player_card::Bout {
        won: true,
        fighter: me,
        boss: true,
        daily_boss: true,
        squad: 5,
        seconds: 151,
        ..Default::default()
    };
    app.last_reward = Some(record.apply_bout(&bout, &boss, &date, seed, &roster));
    app.player.boss_best = record.boss_best.clone();
    app.screen = Screen::Results { winner: 0, cur: 0 };
    screen(app, dir, "boss-results-record", 30).await;
    app.last_reward = None;
    app.screen = Screen::ArenaSetup { row: 3 };
    screen(app, dir, "boss-setup-record", 40).await;
}

async fn phase_shot(app: &mut App, dir: &str, ratio: f32) {
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        if let Some(b) = s.m.boss_index() {
            let f = &mut s.m.fighters[b];
            f.life = f.life_max * ratio;
        }
        for _ in 0..24 {
            s.step_visual(c, audio);
        }
        println!(
            "boss: life {:.0}% · phase {}",
            ratio * 100.0,
            s.m.boss.map_or(0, |rules| rules.phase)
        );
    }
    screen(app, dir, &format!("boss-life-{:.0}", ratio * 100.0), 1).await;
}

async fn stun_shot(app: &mut App, dir: &str) {
    for (frames, name) in [(40, "boss-stun"), (150, "boss-stun-over")] {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        if let Some(b) = s.m.boss_index().filter(|_| name == "boss-stun") {
            let f = &mut s.m.fighters[b];
            f.life -= f.life_max / ume_engine::matchs::BOSS_LIFE_FACTOR;
        }
        for _ in 0..frames {
            s.step_visual(c, audio);
        }
        println!(
            "boss: {name} · stun {} ticks left · bars {}",
            s.m.boss.map_or(0, |rules| rules.stun),
            s.m.boss.map_or(0, |rules| rules.bars)
        );
        screen(app, dir, name, 1).await;
    }
}

async fn bean_shots(app: &mut App, dir: &str) {
    let (x, y) = (-1040.0, -208.0);
    let step = |app: &mut App, frames: usize, lead_at: Option<(f32, f32)>| {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..frames {
            if let Some((px, py)) = lead_at {
                let f = &mut s.m.fighters[0];
                (f.pos.x, f.pos.y, f.vel.x, f.vel.y) = (px, py, 0.0, 0.0);
            }
            s.step_visual(c, audio);
        }
    };
    step(app, 40, Some((x - 60.0, y)));
    screen(app, dir, "boss-bean", 1).await;
    {
        let f = &mut app.session.as_mut().unwrap().m.fighters[0];
        f.life = f.life_max * 0.3;
    }
    step(app, 1, Some((x, y)));
    step(app, 20, None);
    let m = &app.session.as_ref().unwrap().m;
    println!(
        "boss: bean lead life {:.0}/{:.0}",
        m.fighters[0].life, m.fighters[0].life_max
    );
    screen(app, dir, "boss-bean-eaten", 1).await;
}
