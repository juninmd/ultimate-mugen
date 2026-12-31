use super::{find, snap, stage};
use crate::app::{App, Mode};

fn step(app: &mut App, ticks: usize) {
    let App {
        session, c, audio, ..
    } = app;
    if let Some(s) = session.as_mut() {
        for _ in 0..ticks {
            s.step_visual(c, audio);
        }
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Watch;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
    app.start_fight().await;
    step(app, 420);
    if let Some(s) = app.session.as_mut() {
        let roots = s.m.root_indices();
        if roots.len() >= 2 {
            let (a, b) = (roots[0], roots[1]);
            let mid = (s.m.fighters[a].pos.x + s.m.fighters[b].pos.x) * 0.5;
            s.m.fighters[a].pos.x = mid - 28.0;
            s.m.fighters[b].pos.x = mid + 28.0;
            s.m.fighters[a].facing = 1.0;
            s.m.fighters[b].facing = -1.0;
            s.r.human = vec![s.m.fighters[a].id];
            let def = s.m.fighters[a].def.clone();
            if def.states.contains_key(&200) {
                s.m.change_state(a, 200, def);
            }
        }
        s.r.pov = false;
    }
    step(app, 10);
    if let Some(s) = app.session.as_mut() {
        s.r.pov = false;
    }
    snap(app, dir, "antes", |a| a.draw_session_only()).await;
    if let Some(s) = app.session.as_mut() {
        s.r.pov = true;
    }
    snap(app, dir, "depois", |a| a.draw_session_only()).await;
    if let Some(s) = app.session.as_mut() {
        s.r.pov = false;
    }
    app.session = None;
}
