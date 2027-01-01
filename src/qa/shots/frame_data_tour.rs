use super::{find, snap, stage};
use crate::app::{App, Mode};
use crate::session::dummy::DummyPlan;

const JAB_STATE: i32 = 200;
const READY_LIMIT: usize = 600;

fn step(app: &mut App) {
    let App { session, c, audio, .. } = app;
    session.as_mut().unwrap().step_visual(c, audio);
}

fn clear_banners(app: &mut App) {
    if let Some(s) = app.session.as_mut() {
        s.vfx.banners.clear();
        s.m.texts.clear();
    }
}

fn place(app: &mut App, gap: f32) {
    let s = app.session.as_mut().unwrap();
    let center = s.m.camera.x;
    s.m.fighters[0].pos.x = center - gap / 2.0;
    s.m.fighters[1].pos.x = center + gap / 2.0;
    s.m.fighters[0].facing = 1.0;
    s.m.fighters[1].facing = -1.0;
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Training;
    app.sel = (find(app, "kaito"), find(app, "suzume"), stage(app, "dojo"));
    app.team = None;
    app.start_fight().await;

    {
        let App { session, c, audio, .. } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..READY_LIMIT {
            if s.m.round_state == 2 && s.m.fighters[0].ctrl {
                break;
            }
            s.step_visual(c, audio);
        }
        s.paused = false;
        s.set_dummy_plan(DummyPlan::Stand);
        for _ in 0..20 {
            s.step_visual(c, audio);
        }
    }

    // Inactive baseline: clean idle training scene with the overlay hidden.
    place(app, 120.0);
    clear_banners(app);
    snap(app, dir, "frame-data-overlay-inactive", |a| a.draw_session_only()).await;

    // Active readout: a real standing jab (state 200) at point-blank range.
    place(app, 34.0);
    {
        let s = app.session.as_mut().unwrap();
        s.training_frame.overlay = true;
        let def = s.m.fighters[0].def.clone();
        s.m.change_state(0, JAB_STATE, def);
    }

    let mut contact_tick = None;
    for i in 0..60 {
        step(app);
        let s = app.session.as_ref().unwrap();
        let f0 = &s.m.fighters[0];
        if contact_tick.is_none() && f0.move_contact > 0 {
            contact_tick = Some(s.m.game_time);
            eprintln!("frame-data: contact at +{i} state={} anim={} contact={}", f0.state_no, f0.anim_real, f0.move_contact);
        }
        if contact_tick.is_some() && i >= 6 {
            break;
        }
    }
    clear_banners(app);
    snap(app, dir, "frame-data-overlay-active", |a| a.draw_session_only()).await;

    // Let the exchange resolve so block/hit advantage is computed, then settle
    // both fighters back to a standing idle before the advantage capture.
    let mut resolved = false;
    for i in 0..180 {
        step(app);
        let s = app.session.as_ref().unwrap();
        if !resolved {
            if let Some(fd) = s.training_frame.last {
                if fd.block_advantage != 0 || fd.hit_advantage != 0 {
                    resolved = true;
                    eprintln!("frame-data: advantage resolved at +{i}: {fd:?}");
                }
            }
        }
        let settled = s.m.fighters[0].state_no == 0
            && s.m.fighters[1].state_no == 0
            && s.m.fighters[0].ctrl
            && s.m.fighters[1].ctrl;
        if resolved && settled && i > 20 {
            break;
        }
    }
    {
        let s = app.session.as_ref().unwrap();
        eprintln!(
            "frame-data: final last={:?} states=({}/{}) ctrl=({}/{})",
            s.training_frame.last,
            s.m.fighters[0].state_no,
            s.m.fighters[1].state_no,
            s.m.fighters[0].ctrl,
            s.m.fighters[1].ctrl
        );
        assert!(s.training_frame.overlay, "overlay must stay enabled");
        assert!(s.training_frame.last.is_some(), "overlay must capture the jab");
    }
    clear_banners(app);
    snap(app, dir, "frame-data-overlay-advantage", |a| a.draw_session_only()).await;

    // Canonical "after" hero shot mirrors the active frame under the PR name.
    place(app, 34.0);
    {
        let s = app.session.as_mut().unwrap();
        let def = s.m.fighters[0].def.clone();
        s.m.change_state(0, JAB_STATE, def);
    }
    for i in 0..12 {
        step(app);
        let s = app.session.as_ref().unwrap();
        if s.m.fighters[0].move_contact > 0 && i >= 4 {
            break;
        }
    }
    clear_banners(app);
    snap(app, dir, "frame-data-overlay-after", |a| a.draw_session_only()).await;
}
