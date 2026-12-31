use super::App;
use std::cell::Cell;

pub(crate) const MAX_TICKS_PER_FRAME: usize = 12;

thread_local! {
    static SEEK: Cell<Option<usize>> = const { Cell::new(None) };
}

pub(crate) fn request(tick: usize) {
    SEEK.with(|seek| seek.set(Some(tick)));
}

pub(crate) fn is_seeking() -> bool {
    SEEK.with(|seek| seek.get().is_some())
}

pub(super) fn pending_target() -> Option<usize> {
    SEEK.with(Cell::get)
}

pub(super) fn clear() {
    SEEK.with(|seek| seek.set(None));
}

pub(super) fn steps(current: usize, target: usize) -> usize {
    target.saturating_sub(current).min(MAX_TICKS_PER_FRAME)
}

pub(super) fn needs_rebuild(current: usize, target: usize) -> bool {
    current > target
}

pub(super) async fn apply(app: &mut App) -> bool {
    let Some(target) = pending_target() else {
        return false;
    };
    let Some(replay) = app.replaying.clone() else {
        clear();
        return true;
    };
    let total = replay.rec.len();
    let target = target.min(total);
    let current = app
        .session
        .as_ref()
        .filter(|s| s.is_replay)
        .map(|s| s.rec.len());
    let rebuild = current.map_or(true, |c| needs_rebuild(c, target));
    if rebuild {
        let (speed, paused) = app
            .session
            .as_ref()
            .map(|s| (s.speed(), s.paused))
            .unwrap_or((1.0, false));
        let audio_was = app.audio.enabled;
        app.audio.enabled = false;
        let previous_last = app.last_fight.clone();
        app.last_fight = Some(replay);
        app.start_replay().await;
        app.last_fight = previous_last;
        app.audio.enabled = audio_was;
        if let Some(s) = app.session.as_mut() {
            s.set_speed(speed);
            s.paused = paused;
        }
    }
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else {
        clear();
        return true;
    };
    let steps = steps(s.rec.len(), target);
    if steps > 0 {
        let audio_was = audio.enabled;
        audio.enabled = false;
        ume_shell::watchdog::label("replay:seek");
        for _ in 0..steps {
            s.step_visual(c, audio);
        }
        audio.enabled = audio_was;
    }
    if s.rec.len() >= target {
        clear();
    }
    true
}
