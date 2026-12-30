use super::{find, snap, stage};
use crate::app::{App, Mode};
use crate::session::Pilot;
use ume_engine::input::k;

const READY_LIMIT: usize = 1200;
const LAUNCH_LIMIT: usize = 40;
const AIR_HEIGHT: f32 = 12.0;
const BURST_TICKS: usize = 5;
const GAP: f32 = 24.0;

fn step_with(app: &mut App, p1: u32, p2: u32) {
    let App {
        session, c, audio, ..
    } = app;
    let s = session.as_mut().unwrap();
    s.pilots[0] = Pilot::Replay(vec![p1], 0);
    s.pilots[1] = Pilot::Replay(vec![p2], 0);
    s.step_visual(c, audio);
}

fn side_index(app: &App, side: usize) -> usize {
    app.session
        .as_ref()
        .unwrap()
        .m
        .fighters
        .iter()
        .position(|f| f.side == side && !f.is_helper)
        .expect("root fighter for side")
}

fn report(app: &App, label: &str) {
    let f = &app.session.as_ref().unwrap().m.fighters[side_index(app, 0)];
    println!(
        "{label}: state {} type {} move {} power {:.0} x {:.0} y {:.0}",
        f.state_no, f.state_type, f.move_type, f.power, f.pos.x, f.pos.y
    );
}

fn airborne_hitstun(app: &App) -> bool {
    let f = &app.session.as_ref().unwrap().m.fighters[side_index(app, 0)];
    f.state_type == 'A' && f.move_type == 'H' && f.hit_pause == 0 && f.hit_shake == 0
}

fn launch(app: &mut App) {
    let p1 = side_index(app, 0);
    let p2 = side_index(app, 1);
    {
        let m = &mut app.session.as_mut().unwrap().m;
        let cx = m.camera.x;
        m.fighters[p1].pos.x = cx - GAP / 2.0;
        m.fighters[p2].pos.x = cx + GAP / 2.0;
        m.fighters[p1].facing = 1.0;
        m.fighters[p2].facing = -1.0;
    }
    for _ in 0..6 {
        step_with(app, 0, k::D);
    }
    for _ in 0..LAUNCH_LIMIT {
        step_with(app, 0, k::D | k::Y);
        if airborne_hitstun(app) {
            break;
        }
    }
    for _ in 0..LAUNCH_LIMIT {
        if airborne_hitstun(app) {
            let f = &app.session.as_ref().unwrap().m.fighters[p1];
            if f.pos.y <= f.ground_level - AIR_HEIGHT {
                break;
            }
        }
        step_with(app, 0, 0);
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let original = app.settings;
    app.settings.knockdown = 0;
    app.mode = Mode::Cpu;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
    app.start_fight().await;
    let p1 = side_index(app, 0);
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for pilot in s.pilots.iter_mut() {
            *pilot = Pilot::Replay(vec![], 0);
        }
        for _ in 0..READY_LIMIT {
            if s.m.round_state == 2 && s.m.fighters.iter().any(|f| f.side == 0 && f.ctrl) {
                break;
            }
            s.step_visual(c, audio);
        }
    }
    launch(app);
    app.session.as_mut().unwrap().m.fighters[p1].power = 500.0;
    report(app, "burst-1-airborne-hitstun");
    let hurt = app.session.as_ref().unwrap().m.fighters[p1].life;
    println!("burst-1 p1 life {hurt:.0}");
    snap(app, dir, "burst-1-airborne-hitstun", |a| {
        a.draw_session_only()
    })
    .await;
    for tick in 0..BURST_TICKS {
        step_with(app, if tick == 0 { k::X | k::A | k::B } else { 0 }, 0);
    }
    report(app, "burst-2-after-input");
    let after = &app.session.as_ref().unwrap().m.fighters[p1];
    println!(
        "burst-2 invulnerable {} life {:.0}",
        after
            .not_hit_by
            .iter()
            .flatten()
            .any(|(attr, _)| attr.contains("SCA")),
        after.life
    );
    snap(app, dir, "burst-2-after-input", |a| a.draw_session_only()).await;
    app.session = None;
    app.settings = original;
}
