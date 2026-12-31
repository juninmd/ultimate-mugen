use crate::app::arcade::{ArcadeRun, BOSS_PICK};
use crate::app::cutscene::interlude::WATCH;
use crate::app::{App, Mode, Screen};
use crate::usurper::Usurper;

const MOST_RIVALS: usize = 8;

fn param(name: &str) -> Option<String> {
    crate::query_params()
        .into_iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

fn number(name: &str) -> Option<usize> {
    param(name).and_then(|value| value.parse().ok())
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
    let Some(beaten) =
        number("e2e_arcade_beaten").filter(|beaten| (1..MOST_RIVALS).contains(beaten))
    else {
        return;
    };
    app.mode = Mode::Arcade;
    app.boss_progression.clears = 1;
    if let Some(run) = app.arcade.as_mut() {
        run.boss = None;
    }
    let Some(boss) = app.boss_idx() else { return };
    let hero = app.sel.0;
    let count = number("e2e_arcade_rivals")
        .unwrap_or(MOST_RIVALS)
        .clamp(beaten, MOST_RIVALS);
    let rivals = (0..app.reg.chars.len())
        .filter(|&i| i != hero && i != boss && !app.reg.chars[i].boss)
        .take(count);
    let ladder: Vec<usize> = rivals
        .chain(std::iter::repeat_n(
            boss,
            crate::boss::phases(&app.reg.chars[boss].id),
        ))
        .collect();
    let mut run = ArcadeRun::at(ladder, beaten - 1).facing(Some(boss));
    run.told = if param("e2e_dream").is_some() {
        WATCH
    } else {
        u8::MAX
    };
    app.sel.1 = run.ladder[run.index];
    app.arcade = Some(run);
    if param("e2e_usurper").is_some() {
        Usurper::crown(crate::boss::clean_id(&app.reg.chars[hero].id));
    }
    app.usurper_takes_the_last_rung();
    app.screen = Screen::Results { winner: 0, cur: 0 };
}

pub(super) fn drop_hero(app: &mut App) {
    let Some(after) = number("e2e_hero_falls") else {
        return;
    };
    if app.arcade_boss_phase() == 0 {
        return;
    }
    let ready = |m: &&mut ume_engine::matchs::Match| {
        m.round_state == 2 && m.oaths.kept == 0 && m.oaths.left > 0 && m.round_time > after as i32
    };
    let Some(m) = app
        .session
        .as_mut()
        .map(|session| &mut session.m)
        .filter(ready)
    else {
        return;
    };
    for f in m.fighters.iter_mut().filter(|f| f.side == 0) {
        f.life = 0.0;
    }
}

pub(super) fn state(app: &App) -> String {
    let id = |index: usize| format!("\"{}\"", app.reg.chars[index].id.replace('"', ""));
    let Some(run) = app.arcade.as_ref() else {
        return "null".into();
    };
    let sworn: Vec<String> = app.waiting_allies().into_iter().map(id).collect();
    let foe = run
        .ladder
        .get(run.index)
        .map_or("null".into(), |&foe| id(foe));
    let throne = Usurper::load().map_or("null".into(), |usurper| format!("\"{}\"", usurper.id));
    let (left, kept) = app.session.as_ref().map_or((0, 0), |session| {
        (session.m.oaths.left, session.m.oaths.kept)
    });
    let (attack, life) = (
        run.fate.attack(),
        run.fate.life(app.arcade_boss_phase() > 0),
    );
    let powers = app.session.as_ref().map_or(String::new(), |session| {
        session
            .m
            .fighters
            .iter()
            .filter(|f| !f.is_helper)
            .map(|f| format!("[{:.2},{:.2},{:.0}]", f.attack_mul, f.defence_mul, f.power))
            .collect::<Vec<_>>()
            .join(",")
    });
    format!("{{\"index\":{},\"foe\":{foe},\"sworn\":[{}],\"attack\":{attack},\"life\":{life},\"left\":{left},\"kept\":{kept},\"throne\":{throne},\"usurper\":{},\"edges\":[{powers}]}}", run.index, sworn.join(","), app.meets_the_usurper())
}
