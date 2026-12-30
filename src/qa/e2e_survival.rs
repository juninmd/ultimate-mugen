use crate::app::{App, Mode};
use std::cell::Cell;

fn param(name: &str) -> Option<String> {
    crate::query_params()
        .into_iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

thread_local!(static ARMED: Cell<bool> = const { Cell::new(true) });

pub(super) fn force(app: &mut App) {
    if param("e2e_survival_ko").is_none() || app.mode != Mode::Survival {
        return;
    }
    if app.survival_snapshot().is_none_or(|(round, _)| round != 1) {
        return;
    }
    let Some(session) = app.session.as_mut() else {
        return;
    };
    if session.m.round_state != 2 || !ARMED.with(|armed| armed.replace(false)) {
        return;
    }
    for f in session.m.fighters.iter_mut().filter(|f| !f.is_helper) {
        if f.side == 0 {
            f.life = (f.life_max * 0.35).max(1.0);
        } else {
            f.life = 0.0;
        }
    }
}

pub(super) fn state(app: &App) -> String {
    app.survival_snapshot().map_or_else(
        || "null".into(),
        |(round, life)| format!("{{\"round\":{round},\"life\":{life:.4}}}"),
    )
}
