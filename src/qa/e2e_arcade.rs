use crate::app::arcade::{Ally, ArcadeRun};
use crate::app::{App, Mode, Screen};

fn param(name: &str) -> Option<String> {
    crate::query_params().into_iter().find(|(key, _)| key == name).map(|(_, value)| value)
}

pub(super) fn jump(app: &mut App) {
    if !matches!(app.screen, Screen::Cutscene { kind: 0, .. }) {
        return;
    }
    let count = |name| param(name).and_then(|value| value.parse::<usize>().ok()).filter(|clears| *clears <= 2);
    let (ending, before) = (count("e2e_arcade_clear"), count("e2e_arcade_boss"));
    let Some(clears) = ending.or(before) else { return };
    app.boss_progression.clears = clears;
    if let Some(run) = app.arcade.as_mut() {
        run.boss = None;
    }
    let Some(boss) = app.boss_idx() else { return };
    app.mode = Mode::Arcade;
    app.sel.1 = boss;
    let rungs = if ending.is_none() && clears == 0 { 3 } else { 1 };
    let rung = count("e2e_arcade_rung").unwrap_or(0).min(rungs - 1);
    app.arcade = Some(ArcadeRun::at(vec![boss; rungs], rung).facing(Some(boss)));
    app.screen = if ending.is_some() { Screen::Results { winner: 0, cur: 0 } } else { Screen::Cutscene { kind: [1, 3, 4][rung], page: 0, t: 0.0 } };
}

pub(super) fn state(app: &App) -> String {
    let Some(run) = app.arcade.as_ref() else { return "null".into() };
    let quoted = |text: &str| format!("\"{}\"", text.replace('"', ""));
    let stage = app.reg.stages.get(app.sel.2).map_or("null".into(), |stage| quoted(&stage.id));
    let arena = app.final_arena().map_or("null".into(), |arena| quoted(arena.id));
    let ally = match run.ally {
        Ally::Unasked => "null".into(),
        Ally::Solo => quoted("solo"),
        Ally::Joined(index) => quoted(&app.reg.chars[index].id),
    };
    let (kind, page) = match &app.screen {
        Screen::Cutscene { kind, page, .. } => (*kind as i64, *page as i64),
        _ => (-1, -1),
    };
    let scene = if kind == 6 { page.to_string() } else { "null".into() };
    format!("{{\"fight\":{},\"stage\":{stage},\"arena\":{arena},\"ally\":{ally},\"kind\":{kind},\"page\":{page},\"storyboard\":{},\"scene\":{scene}}}", run.index + 1, kind == 6)
}
