use super::finale_tour::{export, place};
use crate::app::{App, Screen};
use crate::gfx::*;
use crate::session::Pilot;
use crate::shots::find;
use ume_engine::ai::Ai;
use ume_engine::matchs::{Ordeal, PerilKind};

const SCENES: [(u8, usize, f32); 8] = [
    (21, 0, 4.0),
    (21, 1, 3.0),
    (21, 2, 1.9),
    (21, 3, 2.6),
    (21, 4, 3.0),
    (21, 5, 4.0),
    (21, 6, 4.0),
    (5, 0, 0.85),
];
const TRIAL: u8 = 21;
const AUDIENCE: u8 = 22;
const WATCH_TICKS: usize = 7000;
const HERO_LEVEL: i32 = 8;
const OPEN_EARLY: i32 = 349;
const OPEN_LATE: i32 = 300;
const TRIALS: [(&str, usize); 10] = [
    ("court", 2),
    ("storm", 0),
    ("caldera", 1),
    ("deck", 6),
    ("throne", 2),
    ("whiteout", 4),
    ("moonless", 8),
    ("mirage", 3),
    ("toll", 5),
    ("bloom", 7),
];

pub fn boss_of(only: &str) -> Option<usize> {
    TRIALS
        .iter()
        .find(|(name, _)| *name == only)
        .map(|&(_, boss)| boss)
}

fn peril_shot(ordeal: &Ordeal, hero: f32) -> Option<&'static str> {
    ordeal
        .live_perils()
        .find_map(|peril| match (peril.kind, peril.loose()) {
            (PerilKind::Ray, false) if peril.warning() > 0.8 => Some("ray-warning"),
            (PerilKind::Ray, true) if peril.ahead_of(hero) < 150.0 => Some("ray"),
            (PerilKind::Blade, false) if peril.warning() > 0.8 => Some("blade-warning"),
            (PerilKind::Blade, true) if peril.ahead_of(hero) < 120.0 => Some("blade"),
            (PerilKind::Bolt, false) if peril.warning() > 0.8 => Some("bolt-warning"),
            (PerilKind::Bolt, true) if peril.age * 4 > peril.nature.ticks => Some("bolt"),
            _ => None,
        })
}

fn gun_shot(ordeal: &Ordeal) -> Option<&'static str> {
    let burning = ordeal.battery.guns().iter().any(|gun| gun.fuse > 0);
    let flying = ordeal.battery.shots().any(|shot| shot.age > 3);
    flying.then_some("cannonball").or(burning.then_some("fuse"))
}

fn duel_shot(ordeal: &Ordeal) -> Option<&'static str> {
    let left = ordeal.toll.duel?.left;
    match left {
        60..=80 => Some("duel"),
        1..=8 => Some("duel-last"),
        _ => None,
    }
}

fn court_shot(ordeal: &Ordeal) -> Option<&'static str> {
    let court = &ordeal.court;
    let hung = court.chandeliers();
    match (court.order, court.wave) {
        (20..=50, 0) => Some("order"),
        (20..=50, 2) => Some("order-last"),
        _ if hung.iter().any(|c| (8..=14).contains(&c.falling)) => Some("falling"),
        _ if hung.iter().any(|c| c.rest > 654) => Some("crash"),
        (0, 1) if court.left() + 2 <= court.total() => Some("wave-one"),
        (0, 2) if ordeal.live_perils().next().is_none() => Some("wave-two"),
        (0, 3) if court.left() <= 2 => Some("last-guards"),
        _ => None,
    }
}

fn moment(ordeal: &Ordeal, hero: f32) -> Option<&'static str> {
    match (ordeal.globe, ordeal.taken) {
        (Some(globe), _) if globe.age >= 16 => Some("globe-open"),
        (Some(globe), _) if globe.age >= 6 => Some("globe"),
        (None, 3) => Some("three-hits"),
        (None, _) if (1..=OPEN_LATE).contains(&ordeal.crack) => Some("cracked"),
        (None, _) if (OPEN_LATE..OPEN_EARLY).contains(&ordeal.crack) => Some("burst"),
        _ => gun_shot(ordeal)
            .or_else(|| court_shot(ordeal))
            .or_else(|| duel_shot(ordeal))
            .or_else(|| peril_shot(ordeal, hero)),
    }
}

async fn cutscene(app: &mut App, dir: &str, name: &str, kind: u8) {
    for (scene, page, t) in SCENES {
        let kind = if scene == TRIAL { kind } else { scene };
        app.screen = Screen::Cutscene { kind, page, t };
        app.trans = 0.0;
        for _ in 0..20 {
            app.frame().await;
            next_frame().await;
        }
        app.screen = Screen::Cutscene { kind, page, t };
        app.trans = 0.0;
        app.frame().await;
        export(dir, &format!("{name}-scene{kind}-{page}")).await;
    }
}

pub async fn run(app: &mut App, dir: &str, trial: &str, boss: usize) {
    let rungs = crate::boss::phases(crate::boss::FINAL_BOSSES[boss]);
    let held = trial == "court";
    let (rung, kind) = if held {
        (rungs - 2, AUDIENCE)
    } else {
        (rungs - 1, TRIAL)
    };
    let boss = find(app, crate::boss::FINAL_BOSSES[boss]);
    if let Ok(code) = std::env::var("UME_LANG") {
        app.settings.lang = crate::i18n::Lang::from_code(&code);
        crate::i18n::set(app.settings.lang);
    }
    let ally = std::env::var("UME_ALLY").ok().map(|id| find(app, &id));
    if std::env::var_os("UME_FIGHT_ONLY").is_none() {
        place(app, boss, rung, rungs, ally);
        cutscene(app, dir, trial, kind).await;
    }
    place(app, boss, rung, rungs, ally);
    app.screen = Screen::Vs { t: 2.0, step: 0 };
    app.trans = 0.0;
    app.frame().await;
    export(dir, &format!("{trial}-versus")).await;
    app.start_fight().await;
    if let Some(s) = app.session.as_mut() {
        s.pilots[0] = Pilot::Cpu(Ai::new(HERO_LEVEL, 7));
    }
    let mut seen: Vec<&'static str> = Vec::new();
    for tick in 0..WATCH_TICKS {
        let App {
            session, c, audio, ..
        } = &mut *app;
        let Some(s) = session.as_mut() else { return };
        s.m.fighters[0].life = s.m.fighters[0].life_max;
        s.step_visual(c, audio);
        let Some(ordeal) = s.m.ordeal.as_ref() else {
            return;
        };
        let name = match s.m.round_state {
            2 if s.m.round_time < 60 => Some("opening"),
            2 => moment(ordeal, s.m.fighters[0].pos.x),
            _ => None,
        };
        let Some(name) = name.filter(|name| !seen.contains(name)) else {
            continue;
        };
        seen.push(name);
        let (life, foe) = (s.m.fighters[0].life, s.m.fighters[1].life);
        println!("{name} at tick {tick}: hero {life}, boss {foe}");
        app.draw_session_only();
        next_frame().await;
        app.draw_session_only();
        export(dir, &format!("{trial}-{name}")).await;
    }
}
