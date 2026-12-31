use super::{find, screen, stage};
use crate::app::{App, Mode};
use crate::i18n::{self, Lang};
use ume_engine::matchs::AnnounceKind;

fn step_until(app: &mut App, kind: AnnounceKind, max: usize) {
    let App {
        session, c, audio, ..
    } = app;
    let s = session.as_mut().unwrap();
    for _ in 0..max {
        if s.m.announce.as_ref().is_some_and(|a| a.kind == kind) {
            break;
        }
        s.step_visual(c, audio);
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    for (lang, code) in [(Lang::En, "en"), (Lang::Pt, "pt"), (Lang::Es, "es")] {
        app.settings.lang = lang;
        i18n::set(lang);
        app.mode = Mode::Cpu;
        app.team = None;
        app.sel = (find(app, "kaito"), find(app, "akio"), stage(app, "dojo"));
        app.start_fight().await;
        step_until(app, AnnounceKind::Round, 900);
        screen(app, dir, &format!("{code}-round"), 1).await;
        step_until(app, AnnounceKind::Fight, 300);
        screen(app, dir, &format!("{code}-fight"), 1).await;
        {
            let App {
                session, c, audio, ..
            } = app;
            let s = session.as_mut().unwrap();
            s.m.fighters[1].life = 0.0;
            for _ in 0..900 {
                if s.m
                    .announce
                    .as_ref()
                    .is_some_and(|a| a.kind == AnnounceKind::Ko)
                {
                    break;
                }
                s.step_visual(c, audio);
            }
        }
        screen(app, dir, &format!("{code}-ko"), 1).await;
        step_until(app, AnnounceKind::Win, 1500);
        screen(app, dir, &format!("{code}-win"), 1).await;
    }
    app.settings.lang = Lang::En;
    i18n::set(Lang::En);
    callout_shots(app, dir).await;
}

async fn callout_shots(app: &mut App, dir: &str) {
    let saved = crate::tweaks::current().move_callouts;
    for (on, name) in [(true, "callouts-on"), (false, "callouts-off")] {
        crate::tweaks::set_accessibility("move_callouts", if on { "true" } else { "false" });
        app.mode = Mode::Watch;
        app.team = None;
        app.sel = (find(app, "akio"), find(app, "bruno"), stage(app, "spirit"));
        app.start_fight().await;
        {
            let App {
                session, c, audio, ..
            } = app;
            let s = session.as_mut().unwrap();
            for _ in 0..900 {
                if s.m.round_state == 2 && s.m.fighters[0].ctrl {
                    break;
                }
                s.step_visual(c, audio);
            }
            for _ in 0..120 {
                if s.m.announce.is_none() {
                    break;
                }
                s.step_visual(c, audio);
            }
            for f in s.m.fighters.iter_mut() {
                f.power = 3000.0;
            }
            let def = s.m.fighters[0].def.clone();
            if def
                .movelist
                .iter()
                .any(|mv| mv.state == 3000 && mv.cost >= 500.0)
            {
                s.m.change_state(0, 3000, def);
            }
            for _ in 0..8 {
                s.step_visual(c, audio);
            }
            let f = &s.m.fighters[0];
            println!(
                "{name}: state {} time {} pause {}",
                f.state_no,
                f.state_time,
                s.m.pause.is_some()
            );
        }
        screen(app, dir, name, 0).await;
    }
    crate::tweaks::set_accessibility("move_callouts", if saved { "true" } else { "false" });
    crate::tweaks::set_accessibility("move_callouts", "true");
    app.session = None;
    app.screen = crate::app::Screen::Settings {
        tab: 5,
        cur: 7,
        from_fight: false,
    };
    screen(app, dir, "callouts-setting", 60).await;
    crate::tweaks::set_accessibility("move_callouts", if saved { "true" } else { "false" });
}
