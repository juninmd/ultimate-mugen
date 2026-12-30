use super::{find, snap, stage};
use crate::app::{App, Mode};

const FIGHT_TICKS: usize = 330;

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
    let saved = crate::tweaks::current().hud_opacity;
    app.mode = Mode::Watch;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "shion"), stage(app, "dojo"));
    app.start_fight().await;
    step(app, FIGHT_TICKS);
    if let Some(s) = app.session.as_mut() {
        s.m.fighters[1].life *= 0.55;
        for f in s.m.fighters.iter_mut() {
            f.power = 1400.0;
        }
    }
    crate::tweaks::set_accessibility("hud_opacity", "1.0");
    snap(app, dir, "hud-opacity-100", |a| a.draw_session_only()).await;
    crate::tweaks::set_accessibility("hud_opacity", "0.3");
    snap(app, dir, "hud-opacity-30", |a| a.draw_session_only()).await;
    crate::tweaks::set_accessibility("hud_opacity", &format!("{saved}"));
    app.session = None;
}
