use super::{find, frames, screen, stage};
use crate::app::{App, Mode};
use crate::session::dummy::DummyPlan;
use crate::session::dummy_tape;
use ume_engine::input::k;

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::Training;
    app.sel = (find(app, "kaito"), find(app, "suzume"), stage(app, "dojo"));
    app.team = None;
    app.start_fight().await;
    dummy_tape::start_recording();
    for i in 0..150 {
        let bits = match i % 50 {
            0..=19 => k::R,
            20..=24 => k::X,
            _ => 0,
        };
        dummy_tape::record(bits, 1.0);
    }
    app.dummy_plan = DummyPlan::Playback;
    if let Some(s) = app.session.as_mut() {
        s.set_dummy_plan(DummyPlan::Playback);
        s.hud.inject_last_combo(7, 214.0);
    }
    dummy_tape::stop_recording();
    screen(app, dir, "training-best-before", 120).await;
    if let Some(s) = app.session.as_mut() {
        s.hud = crate::hud::Hud::new();
    }
    screen(app, dir, "training-best-after", 30).await;
    training_reset_shots(app, dir).await;
    training_infinite_shots(app, dir).await;
    training_step_shots(app, dir).await;
    training_input_history_shots(app, dir).await;
    training_stats_shots(app, dir).await;
    training_dummy_guard_shots(app, dir).await;
    training_speed_shots(app, dir).await;
}

fn live_training_combo(s: &mut crate::session::Session, hits: i32, damage: f32, on: bool) {
    let roots = s.m.root_indices();
    let att = roots[0];
    let def = roots[1];
    let att_id = s.m.fighters[att].id;
    let opp = &mut s.m.fighters[def];
    opp.move_type = if on { 'H' } else { 'I' };
    opp.ghv.hitcount = if on { hits } else { 0 };
    opp.last_hit_by = on.then_some(att_id);
    s.m.fighters[att].combo_damage = if on { damage } else { 0.0 };
}

async fn training_stats_shots(app: &mut App, dir: &str) {
    if let Some(s) = app.session.as_mut() {
        s.paused = false;
        s.hud.inject_training_combo(9, 312.0, false);
    }
    screen(app, dir, "training-stats-best", 4).await;
    if let Some(s) = app.session.as_mut() {
        live_training_combo(s, 4, 96.0, true);
    }
    screen(app, dir, "training-stats-current", 4).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(2, 2, &[]);
    screen(app, dir, "pause-training-stats", 30).await;
    app.reset_training_stats();
    if let Some(s) = app.session.as_mut() {
        live_training_combo(s, 0, 0.0, false);
        s.paused = true;
    }
    screen(app, dir, "pause-training-stats-reset", 4).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = false;
    }
    screen(app, dir, "training-stats-reset", 4).await;
}

async fn training_input_history_shots(app: &mut App, dir: &str) {
    app.set_input_history(true);
    if let Some(s) = app.session.as_mut() {
        s.paused = false;
        s.inputs = vec![
            (0, 18),
            (k::D, 3),
            (k::D | k::R, 3),
            (k::R, 4),
            (k::R | k::X, 2),
            (0, 12),
            (k::X, 2),
            (0, 8),
            (k::Y, 2),
            (k::D, 5),
            (k::D | k::A, 2),
            (0, 9),
            (k::R, 6),
            (k::R | k::W, 2),
        ];
    }
    screen(app, dir, "training-input-history-on", 4).await;
    app.set_input_history(false);
    screen(app, dir, "training-input-history-off", 4).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(2, 1, &[]);
    screen(app, dir, "pause-training-input-history-off", 30).await;
    app.set_input_history(true);
    screen(app, dir, "pause-training-input-history-on", 30).await;
}

async fn training_step_shots(app: &mut App, dir: &str) {
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(0, 9, &[]);
    screen(app, dir, "pause-training-frame-step", 30).await;
    let before = app.session.as_ref().map_or(0, |s| s.m.game_time);
    app.training_step_frame();
    let after = app.session.as_ref().map_or(0, |s| s.m.game_time);
    assert_eq!(
        after,
        before + 1,
        "frame step must advance exactly one tick"
    );
    println!("training frame step: {before} -> {after}");
    screen(app, dir, "training-frame-step-advanced", 2).await;
}

async fn training_reset_shots(app: &mut App, dir: &str) {
    if let Some(s) = app.session.as_mut() {
        s.training_reset();
        let roots = s.m.root_indices();
        if let (Some(&a), Some(&b)) = (roots.first(), roots.get(1)) {
            s.m.fighters[a].pos.x = -150.0;
            s.m.fighters[b].pos.x = -95.0;
            s.m.fighters[a].life = s.m.fighters[a].life_max * 0.35;
            s.m.fighters[b].life = s.m.fighters[b].life_max * 0.6;
        }
    }
    frames(app, 6).await;
    screen(app, dir, "training-reset-before", 4).await;
    if let Some(s) = app.session.as_mut() {
        s.training_reset();
    }
    screen(app, dir, "training-reset-after", 8).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(0, 6, &[]);
    screen(app, dir, "pause-training-reset", 30).await;
}

async fn training_infinite_shots(app: &mut App, dir: &str) {
    app.training_infinite = false;
    if let Some(s) = app.session.as_mut() {
        s.set_training_infinite(false);
        s.paused = false;
        let roots = s.m.root_indices();
        for &i in &roots {
            s.m.fighters[i].life = s.m.fighters[i].life_max * 0.35;
            s.m.fighters[i].power = 120.0;
        }
    }
    screen(app, dir, "training-infinite-before", 4).await;
    if let Some(s) = app.session.as_ref() {
        for &i in &s.m.root_indices() {
            let f = &s.m.fighters[i];
            assert!(
                f.power >= 120.0 && f.power < 500.0,
                "training meter must stay spent with infinite off, got {}",
                f.power
            );
        }
    }
    app.training_infinite = true;
    if let Some(s) = app.session.as_mut() {
        s.set_training_infinite(true);
    }
    screen(app, dir, "training-infinite-after", 8).await;
    if let Some(s) = app.session.as_ref() {
        for &i in &s.m.root_indices() {
            assert_eq!(
                s.m.fighters[i].power, s.m.fighters[i].power_max,
                "infinite refills training meter"
            );
        }
    }
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(0, 4, &[]);
    screen(app, dir, "pause-training-infinite", 30).await;
}

async fn training_speed_shots(app: &mut App, dir: &str) {
    if let Some(s) = app.session.as_mut() {
        s.paused = false;
    }
    app.training_speed = 2; // 50%
    app.apply_training_speed();
    frames(app, 10).await;
    screen(app, dir, "training-speed-50-hud", 4).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(0, 5, &[]);
    screen(app, dir, "pause-training-speed", 30).await;
    app.training_speed = 0;
    app.apply_training_speed();
}

async fn training_dummy_guard_shots(app: &mut App, dir: &str) {
    app.dummy_plan = DummyPlan::GuardRandom;
    if let Some(s) = app.session.as_mut() {
        s.set_dummy_plan(DummyPlan::GuardRandom);
        s.paused = false;
    }
    frames(app, 12).await;
    screen(app, dir, "training-dummy-random-guard-hud", 4).await;
    if let Some(s) = app.session.as_mut() {
        s.paused = true;
    }
    app.pause_preview(0, 3, &[]);
    screen(app, dir, "pause-dummy-random-guard", 30).await;
    app.dummy_plan = DummyPlan::Stand;
    if let Some(s) = app.session.as_mut() {
        s.set_dummy_plan(DummyPlan::Stand);
        s.paused = false;
    }
}
