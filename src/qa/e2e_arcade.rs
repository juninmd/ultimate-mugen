use crate::app::arcade::{Ally, ArcadeRun, BOSS_PICK};
use crate::app::{App, Mode, Screen};

fn param(name: &str) -> Option<String> {
    crate::query_params()
        .into_iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

pub(super) fn jump(app: &mut App) {
    if !matches!(
        app.screen,
        Screen::Cutscene {
            kind: 0 | BOSS_PICK,
            ..
        }
    ) {
        return;
    }
    let count = |name| {
        param(name)
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|clears| *clears <= crate::boss::FINAL_BOSSES.len())
    };
    let (ending, before) = (count("e2e_arcade_clear"), count("e2e_arcade_boss"));
    let Some(clears) = ending.or(before) else {
        return;
    };
    app.boss_progression.clears = clears;
    if let Some(run) = app.arcade.as_mut() {
        run.boss = None;
    }
    let Some(boss) = app.boss_idx() else { return };
    app.mode = Mode::Arcade;
    app.sel.1 = boss;
    let rungs = if ending.is_some() {
        1
    } else {
        crate::boss::phases(&app.reg.chars[boss].id)
    };
    let rung = if ending.is_some() {
        0
    } else {
        count("e2e_arcade_rung").unwrap_or(0).min(rungs - 1)
    };
    app.arcade = Some(ArcadeRun::at(vec![boss; rungs], rung).facing(Some(boss)));
    let won = ending.is_some() || param("e2e_arcade_won").is_some();
    app.screen = if won {
        Screen::Results { winner: 0, cur: 0 }
    } else {
        Screen::Cutscene {
            kind: app.phase_scene(rung + 1),
            page: 0,
            t: 0.0,
        }
    };
}

pub(super) fn skip_first_round(app: &mut App) {
    if param("e2e_round").as_deref() != Some("2") {
        return;
    }
    if let Some(m) = app
        .session
        .as_mut()
        .map(|session| &mut session.m)
        .filter(|m| m.round_no == 1 && m.round_state == 2 && m.rounds_to_win > 1)
    {
        m.wins = [1, 0];
        m.round_no = 2;
        m.start_round();
    }
}

pub(super) fn drop_rivals(app: &mut App) {
    let Some(after) = param("e2e_fall").and_then(|ticks| ticks.parse::<i32>().ok()) else {
        return;
    };
    let Some(m) = app
        .session
        .as_mut()
        .map(|session| &mut session.m)
        .filter(|m| m.round_state == 2 && m.round_time > after)
    else {
        return;
    };
    for f in m.fighters.iter_mut().filter(|f| f.side == 1) {
        f.life = 0.0;
    }
}

pub(super) fn break_boss_bars(app: &mut App) {
    let Some(lost) = param("e2e_boss_bars").and_then(|value| value.parse::<f32>().ok()) else {
        return;
    };
    let Some(m) = app
        .session
        .as_mut()
        .map(|session| &mut session.m)
        .filter(|m| m.final_boss && m.round_state == 2)
    else {
        return;
    };
    for f in m
        .fighters
        .iter_mut()
        .filter(|f| f.side == 1 && !f.is_helper && f.life_bars > 1)
    {
        let left = (1.0 - lost / f.life_bars as f32).max(0.0) * f.life_max;
        f.life = f.life.min((left - 1.0).max(1.0));
    }
}

pub(super) fn state(app: &App) -> String {
    let quoted = |text: &str| format!("\"{}\"", text.replace('"', ""));
    let Some(run) = app.arcade.as_ref() else {
        return match app.screen {
            Screen::Cutscene {
                kind: BOSS_PICK,
                page,
                ..
            } => {
                let bosses: Vec<String> = app
                    .final_bosses(app.sel.0, app.boss_pick_mate())
                    .into_iter()
                    .map(|i| quoted(&app.reg.chars[i].id))
                    .collect();
                format!(
                    "{{\"kind\":{BOSS_PICK},\"page\":{page},\"bosses\":[{}]}}",
                    bosses.join(",")
                )
            }
            _ => "null".into(),
        };
    };
    let boss = run
        .boss
        .map_or("null".into(), |index| quoted(&app.reg.chars[index].id));
    let stage = app
        .reg
        .stages
        .get(app.sel.2)
        .map_or("null".into(), |stage| quoted(&stage.id));
    let arena = app
        .final_arena()
        .map_or("null".into(), |arena| quoted(arena.id));
    let ally = match run.ally {
        Ally::Unasked => "null".into(),
        Ally::Solo => quoted("solo"),
        Ally::Joined(index) => quoted(&app.reg.chars[index].id),
    };
    let (kind, page) = match &app.screen {
        Screen::Cutscene { kind, page, .. } => (*kind as i64, *page as i64),
        _ => (-1, -1),
    };
    let hero = quoted(&app.reg.chars[app.sel.0].id);
    let puppet = app
        .puppet()
        .map_or("null".into(), |index| quoted(&app.reg.chars[index].id));
    let scene = if kind == 6 {
        page.to_string()
    } else {
        "null".into()
    };
    let ordeal = app
        .session
        .as_ref()
        .and_then(|session| session.m.ordeal.as_ref())
        .map_or("null".into(), |ordeal| format!("\"{:?}\"", ordeal.rite));
    format!("{{\"ordeal\":{ordeal},\"fight\":{},\"stage\":{stage},\"arena\":{arena},\"ally\":{ally},\"boss\":{boss},\"hero\":{hero},\"puppet\":{puppet},\"dream\":{},\"kind\":{kind},\"page\":{page},\"storyboard\":{},\"scene\":{scene}}}", run.index + 1, app.dreaming(), kind == 6)
}
