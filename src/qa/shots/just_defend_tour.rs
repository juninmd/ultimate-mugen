use super::{find, snap, stage};
use crate::app::{App, Mode};
use crate::session::Pilot;
use ume_engine::fighter::HitDefData;

const READY_LIMIT: usize = 1600;
const GAP: f32 = 64.0;
const HOLD_GAP: usize = 3;

fn hit_def() -> HitDefData {
    let mut hd = HitDefData::default();
    hd.attr_state = "S".to_string();
    hd.attr_kind = vec!["NA".to_string()];
    hd.hitflag = "MAF".to_string();
    hd.guardflag = "MA".to_string();
    hd.damage = 80.0;
    hd.guard_damage = 15.0;
    hd.guard_hit_time = 12;
    hd.guard_vel = -6.0;
    hd
}

fn side_fighter(app: &App, side: usize) -> usize {
    app.session
        .as_ref()
        .unwrap()
        .m
        .fighters
        .iter()
        .position(|f| f.side == side && !f.is_helper)
        .expect("root fighter for side")
}

fn step(app: &mut App) {
    let App {
        session, c, audio, ..
    } = app;
    session.as_mut().unwrap().step_visual(c, audio);
}

fn ready_to_guard(app: &mut App, p1: usize, p2: usize) {
    let m = &mut app.session.as_mut().unwrap().m;
    let cx = m.camera.x;
    let f1 = &mut m.fighters[p1];
    f1.pos.x = cx - GAP / 2.0;
    f1.facing = 1.0;
    f1.move_type = 'A';
    f1.hit_pause = 0;
    f1.hit_shake = 0;
    let f2 = &mut m.fighters[p2];
    f2.pos.x = cx + GAP / 2.0;
    f2.facing = -1.0;
    f2.state_no = 130;
    f2.state_type = 'S';
    f2.move_type = 'I';
    f2.ctrl = true;
    f2.hit_over_time = 0;
    f2.hit_pause = 0;
    f2.hit_shake = 0;
}

fn metrics(app: &App, p2: usize) -> (u32, f32, f32) {
    let m = &app.session.as_ref().unwrap().m;
    (
        m.tally.perfect_guards[1],
        m.fighters[p2].life,
        m.fighters[p2].power,
    )
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Watch;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "suzume"), stage(app, "dojo"));
    app.start_fight().await;
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for pilot in s.pilots.iter_mut() {
            *pilot = Pilot::Replay(vec![], 0);
        }
        for _ in 0..READY_LIMIT {
            let ready = s.m.round_state == 2
                && s.m.announce.is_none()
                && s.m.fighters.iter().any(|f| f.side == 0 && f.ctrl);
            if ready {
                break;
            }
            s.step_visual(c, audio);
        }
    }
    let p1 = side_fighter(app, 0);
    let p2 = side_fighter(app, 1);
    {
        let m = &mut app.session.as_mut().unwrap().m;
        m.fighters[p2].life = 800.0;
        m.fighters[p2].power = 100.0;
        m.fighters[p2]
            .asserted_commands
            .push(("holdback".to_string(), 120));
    }
    let hd = hit_def();
    ready_to_guard(app, p1, p2);
    step(app);
    ready_to_guard(app, p1, p2);
    app.session
        .as_mut()
        .unwrap()
        .m
        .apply_hit(p1, p2, &hd, (0.0, 0.0), None);
    step(app);
    let first = metrics(app, p2);
    println!(
        "just-defend-1-timed: perfects {} life {:.0} power {:.0}",
        first.0, first.1, first.2
    );
    snap(app, dir, "just-defend-1-timed", |a| a.draw_session_only()).await;
    app.session.as_mut().unwrap().vfx.update(1.0);

    for _ in 0..HOLD_GAP {
        step(app);
    }
    ready_to_guard(app, p1, p2);
    app.session
        .as_mut()
        .unwrap()
        .m
        .apply_hit(p1, p2, &hd, (0.0, 0.0), None);
    step(app);
    let second = metrics(app, p2);
    println!(
        "just-defend-2-held: perfects {} life {:.0} power {:.0}",
        second.0, second.1, second.2
    );
    snap(app, dir, "just-defend-2-held", |a| a.draw_session_only()).await;
    app.session = None;
}
