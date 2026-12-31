use super::{find, snap, stage};
use crate::app::{App, Mode};
use crate::session::Pilot;
use ume_engine::fighter::HitDefData;

const READY_LIMIT: usize = 1600;
const FAR_GAP: f32 = 80.0;
const NEAR_GAP: f32 = 12.0;
const GUARD_DIST: f32 = 20.0;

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
    hd.guard_dist = GUARD_DIST;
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

fn ready(app: &mut App, p1: usize, p2: usize, gap: f32) {
    let m = &mut app.session.as_mut().unwrap().m;
    let cx = m.camera.x;
    let f1 = &mut m.fighters[p1];
    f1.pos.x = cx - gap / 2.0;
    f1.facing = 1.0;
    f1.move_type = 'A';
    f1.hit_pause = 0;
    f1.hit_shake = 0;
    let f2 = &mut m.fighters[p2];
    f2.pos.x = cx + gap / 2.0;
    f2.facing = -1.0;
    f2.state_no = 130;
    f2.state_type = 'S';
    f2.move_type = 'I';
    f2.ctrl = true;
    f2.hit_over_time = 0;
    f2.hit_pause = 0;
    f2.hit_shake = 0;
    f2.rush.guard_hold = 20;
    f2.rush.perfect = 0;
}

fn clear_visuals(app: &mut App) {
    let s = app.session.as_mut().unwrap();
    s.vfx = crate::vfx::Vfx::new();
    s.m.explods.clear();
    s.m.texts.clear();
    s.m.events.clear();
    s.m.first_attack = None;
}

fn strike(app: &mut App, p1: usize, p2: usize, gap: f32, name: &str) {
    ready(app, p1, p2, gap);
    step(app);
    ready(app, p1, p2, gap);
    let hd = hit_def();
    let m = &mut app.session.as_mut().unwrap().m;
    let at = ((m.fighters[p1].pos.x + m.fighters[p2].pos.x) / 2.0, -55.0);
    m.apply_hit(p1, p2, &hd, at, None);
    step(app);
    let f = &app.session.as_ref().unwrap().m.fighters[p2];
    println!(
        "{name}: guarded {} life {:.0} state {}",
        f.ghv.guarded, f.life, f.state_no
    );
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Watch;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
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
            .push(("holdback".to_string(), 200));
    }
    strike(app, p1, p2, NEAR_GAP, "guard-dist-near");
    snap(app, dir, "guard-dist-near", |a| a.draw_session_only()).await;
    clear_visuals(app);
    app.session.as_mut().unwrap().m.fighters[p2].life = 800.0;
    strike(app, p1, p2, FAR_GAP, "guard-dist-far");
    snap(app, dir, "guard-dist-far", |a| a.draw_session_only()).await;
    app.session = None;
}
