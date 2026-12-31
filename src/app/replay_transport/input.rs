use super::replay_seek;
use super::*;
use std::cell::Cell;

thread_local! {
    static DRAGGING: Cell<bool> = const { Cell::new(false) };
}

pub(in crate::app) fn key_control(paused: bool, ended: bool, k: Keys) -> Option<Control> {
    if k.back {
        return Some(Control::Exit);
    }
    if k.restart {
        return Some(Control::Restart);
    }
    if k.pause {
        return (!ended).then(|| play_pause(paused));
    }
    if k.speed1 {
        return Some(Control::Speed(1.0));
    }
    if k.speed2 {
        return Some(Control::Speed(2.0));
    }
    if k.speed4 {
        return Some(Control::Speed(4.0));
    }
    if k.seek_back != k.seek_fwd {
        return Some(Control::Seek(if k.seek_fwd {
            SEEK_TICKS
        } else {
            -SEEK_TICKS
        }));
    }
    (k.step && paused && !ended).then_some(Control::Step)
}

pub(in crate::app) fn keys(app: &mut App) -> bool {
    let Some(total) = app.replaying.as_ref().map(|r| r.rec.len()) else {
        return false;
    };
    let Some((paused, tick)) = app
        .session
        .as_ref()
        .map(|s| (s.paused, s.rec.len().min(total)))
    else {
        return false;
    };
    let was_ended = ended(tick, total);
    let k = Keys {
        back: app.c.pressed(nav::BACK),
        restart: is_key_pressed(KeyCode::R),
        pause: app.c.pressed(nav::START | nav::OK),
        speed1: is_key_pressed(KeyCode::Key1),
        speed2: is_key_pressed(KeyCode::Key2),
        speed4: is_key_pressed(KeyCode::Key4),
        step: is_key_pressed(KeyCode::Period),
        seek_back: app.c.pressed(nav::LEFT),
        seek_fwd: app.c.pressed(nav::RIGHT),
    };
    let mut control = key_control(paused, was_ended, k);
    if control.is_none() {
        control = clicked_control(app, paused, was_ended);
    }
    if control.is_none() {
        if let Some(target) = pointer_target(app, tick) {
            replay_seek::request(target);
        }
    }
    match control {
        Some(control) => apply(app, control),
        None => false,
    }
}

fn clicked_control(app: &App, paused: bool, ended: bool) -> Option<Control> {
    if ended {
        for (control, (x, y, w, h)) in ended_buttons() {
            if app.clicked_rect(x, y, w, h) {
                return Some(control);
            }
        }
    }
    for (control, (x, y, w, h)) in button_rects() {
        if !app.clicked_rect(x, y, w, h) {
            continue;
        }
        if ended && matches!(control, Control::Pause | Control::Step) {
            return None;
        }
        return Some(if matches!(control, Control::Pause) {
            play_pause(paused)
        } else {
            control
        });
    }
    None
}

fn pointer_target(app: &App, tick: usize) -> Option<usize> {
    let (x, y, w, h) = timeline_rect();
    let p = app.ui.to_virtual(mouse_position().into());
    let inside = p.x >= x && p.x <= x + w && p.y >= y - 10.0 && p.y <= y + h + 10.0;
    let down = is_mouse_button_down(MouseButton::Left);
    let mut dragging = DRAGGING.with(Cell::get);
    if is_mouse_button_pressed(MouseButton::Left) && inside {
        dragging = true;
    } else if !down {
        dragging = false;
    }
    DRAGGING.with(|d| d.set(dragging));
    if !down || !(dragging || inside) {
        return None;
    }
    let total = app.replaying.as_ref().map(|r| r.rec.len()).unwrap_or(0);
    let target = tick_at(((p.x - x) / w).clamp(0.0, 1.0), total);
    (target != tick).then_some(target)
}

fn apply(app: &mut App, control: Control) -> bool {
    match control {
        Control::Pause | Control::Resume => {
            let target = matches!(control, Control::Pause);
            if let Some(s) = app.session.as_mut() {
                if s.paused != target {
                    s.paused = target;
                    app.audio.sfx(if target { "pause" } else { "select" });
                }
            }
            false
        }
        Control::Speed(speed) => {
            if let Some(s) = app.session.as_mut() {
                s.set_speed(speed);
                app.audio.sfx("select");
            }
            false
        }
        Control::Step => {
            let total = app.replaying.as_ref().map(|r| r.rec.len()).unwrap_or(0);
            let App {
                session, c, audio, ..
            } = app;
            if let Some(s) = session.as_mut() {
                if s.paused && s.rec.len() < total {
                    s.step_frame(c, audio);
                }
            }
            false
        }
        Control::Seek(delta) => {
            let total = app.replaying.as_ref().map(|r| r.rec.len()).unwrap_or(0);
            let tick = app
                .session
                .as_ref()
                .map(|s| s.rec.len().min(total))
                .unwrap_or(0);
            let target = chained_seek_target(tick, replay_seek::pending_target(), delta, total);
            replay_seek::request(target);
            false
        }
        Control::Restart => {
            replay_seek::request(0);
            false
        }
        Control::Exit => {
            app.leave_replay();
            true
        }
    }
}
