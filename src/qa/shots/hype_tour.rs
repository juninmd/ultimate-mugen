use super::{find, screen, stage};
use crate::app::{App, Mode};
use crate::i18n::{self, Lang};
use crate::session::Pilot;
use ume_engine::matchs::{Announce, AnnounceKind};

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.settings.lang = Lang::En;
    i18n::set(Lang::En);
    app.mode = Mode::Watch;
    app.team = None;
    app.sel = (find(app, "kaito"), find(app, "suzume"), stage(app, "dojo"));
    app.start_fight().await;
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..900 {
            if s.m.round_state == 2 {
                break;
            }
            s.step_visual(c, audio);
        }
        s.pilots = vec![Pilot::Human(0), Pilot::Human(1)];
        s.m.first_attack = Some(0);
    }
    screen(app, dir, "hype-first-hit", 10).await;
    {
        let s = app.session.as_mut().unwrap();
        s.m.fighters[0].move_hit = 1;
        s.m.fighters[0].move_countered = 1;
        s.m.fighters[0].hit_count = s.m.fighters[0].hit_count.saturating_add(1);
    }
    screen(app, dir, "hype-counter-hit", 10).await;
    {
        let s = app.session.as_mut().unwrap();
        s.m.timer = 360;
        s.m.winner_side = 0;
        s.m.fighters[0].life = 120.0;
        s.m.fighters[0].life_max = 1000.0;
        s.m.announce = Some(Announce {
            text: "K.O.".into(),
            time: 110,
            total: 110,
            kind: AnnounceKind::Ko,
        });
        crate::easter::sync(&s.m);
    }
    screen(app, dir, "hype-last-second", 10).await;
    {
        let s = app.session.as_mut().unwrap();
        s.m.timer = 3600;
        s.m.winner_side = 1;
        s.m.fighters[1].life = 100.0;
        s.m.fighters[1].life_max = 1000.0;
        s.m.announce = Some(Announce {
            text: "K.O.".into(),
            time: 120,
            total: 120,
            kind: AnnounceKind::Ko,
        });
        crate::easter::sync(&s.m);
    }
    screen(app, dir, "hype-comeback", 10).await;
    {
        let s = app.session.as_mut().unwrap();
        s.m.round_time = 600;
        s.m.winner_side = 0;
        s.m.fighters[0].received_damage = 0.0;
        s.m.announce = Some(Announce {
            text: "P1 WINS".into(),
            time: 150,
            total: 150,
            kind: AnnounceKind::Win,
        });
        crate::easter::sync(&s.m);
    }
    screen(app, dir, "hype-perfect", 10).await;
}
