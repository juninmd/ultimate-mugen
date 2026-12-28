use super::App;
use std::cell::Cell;

thread_local! {
    static SEEK: Cell<Option<usize>> = const { Cell::new(None) };
}

pub(crate) fn request(tick: usize) {
    SEEK.with(|seek| seek.set(Some(tick)));
}

pub(crate) fn take() -> Option<usize> {
    SEEK.with(Cell::take)
}

pub(crate) fn is_seeking() -> bool {
    SEEK.with(|seek| seek.get().is_some())
}

pub(super) async fn apply(app: &mut App) {
    let Some(target) = take() else {
        return;
    };
    let Some(replay) = app.replaying.clone() else {
        return;
    };
    let total = replay.rec.len();
    let target = target.min(total);
    let (speed, paused) = app
        .session
        .as_ref()
        .map(|s| (s.speed(), s.paused))
        .unwrap_or((1.0, false));
    let previous_last = app.last_fight.clone();
    app.last_fight = Some(replay);
    app.start_replay().await;
    app.last_fight = previous_last;
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else {
        return;
    };
    let audio_was = audio.enabled;
    audio.enabled = false;
    for _ in 0..target {
        s.step_visual(c, audio);
    }
    audio.enabled = audio_was;
    s.set_speed(speed);
    s.paused = paused;
}
