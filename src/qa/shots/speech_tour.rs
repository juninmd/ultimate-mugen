//! What two fighters say to each other: `UME_TOUR=speech UME_CHARS=a,b UME_LANG=pt ultimate-mugen --shots <dir>`.
use super::{find, screen, stage};
use crate::app::{App, Mode, Screen};

async fn grab(app: &mut App, dir: &str, name: &str) {
    screen(app, dir, name, 2).await;
}

fn play(app: &mut App, ticks: usize) {
    if let Some(s) = app.session.as_mut() {
        for _ in 0..ticks {
            s.step_visual(&mut app.c, &mut app.audio);
        }
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    if let Ok(code) = std::env::var("UME_LANG") {
        app.settings.lang = crate::i18n::Lang::from_code(&code);
        crate::i18n::set(app.settings.lang);
    }
    let chars = std::env::var("UME_CHARS").unwrap_or_else(|_| "suzume,oboro".into());
    let arena = std::env::var("UME_STAGE").unwrap_or_else(|_| "dojo".into());
    let (left, right) = chars.split_once(',').unwrap_or((&chars, "oboro"));
    app.team = None;
    app.mode = Mode::Watch;
    let (a, b) = (find(app, left), find(app, right));
    app.screen = Screen::Select {
        cur: [a, b],
        picking: 0,
        picked: [None, None],
    };
    screen(app, dir, &format!("{left}-select"), 40).await;
    app.screen = Screen::Mugen { view: 0, page: 0 };
    app.roster_tour_focus(a, true, true);
    screen(app, dir, &format!("{left}-sheet"), 60).await;
    app.sel = (a, b, stage(app, &arena));
    app.screen = Screen::Vs { t: 0.0, step: 0 };
    screen(app, dir, &format!("{left}-vs"), 24).await;
    app.start_fight().await;
    for pilot in &mut app.session.as_mut().unwrap().pilots {
        *pilot = crate::session::Pilot::Dummy(Default::default());
    }
    play(app, 85);
    grab(app, dir, &format!("{left}-opens")).await;
    play(app, 95);
    grab(app, dir, &format!("{left}-answered")).await;
    for _ in 0..900 {
        if app
            .session
            .as_ref()
            .is_some_and(|s| s.m.round_state == 2 && s.m.fighters[0].ctrl)
        {
            break;
        }
        play(app, 1);
    }
    let forms = app
        .session
        .as_ref()
        .map_or(0, |s| s.m.fighters[0].form_count());
    for form in 1..=forms {
        play(app, 70);
        if let Some(s) = app.session.as_mut() {
            let id = s.m.fighters[0].id;
            s.m.fighters[0].power = s.m.fighters[0].power_max;
            s.m.fighters[0].form = form as u8;
            s.m.events
                .push(ume_engine::matchs::Event::Transform { fighter: id });
        }
        screen(app, dir, &format!("{left}-form-{form}"), 9).await;
    }
    if let Some(s) = app.session.as_mut() {
        s.m.fighters[1].life = s.m.fighters[1].life_max * 0.2;
    }
    screen(app, dir, &format!("{right}-low-life"), 9).await;
    app.screen = Screen::Results { winner: 0, cur: 0 };
    screen(app, dir, &format!("{left}-wins"), 30).await;
}
