use super::finale_tour::export;
use crate::app::arcade::rivalry::{RivalAfter, RivalNext, RIVAL_AFTER};
use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::modes::rivalry;
use crate::shots::{find, stage};

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    let rival = find(app, "akio");
    let st = stage(app, "dojo");
    let hero_id = crate::boss::clean_id(&app.reg.chars[hero].id).to_string();
    let rival_id = crate::boss::clean_id(&app.reg.chars[rival].id).to_string();
    let hero_name = app.reg.chars[hero].name.clone();
    let rival_name = app.reg.chars[rival].name.clone();

    let _ = rivalry::note_pre(&hero_id, &rival_id);
    let _ = rivalry::note_outcome(&hero_id, &rival_id, false);
    let _ = rivalry::set_bond(&hero_id, &rival_id, rivalry::Bond::Grudge);

    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.sel = (hero, rival, st);
    app.ending_shown = false;
    app.arcade = Some(ArcadeRun::new(vec![rival], None, None).facing(None));
    app.screen = Screen::Cutscene {
        kind: 10,
        page: 1,
        t: 3.0,
    };
    app.trans = 0.0;
    for _ in 0..40 {
        app.frame().await;
        next_frame().await;
    }
    app.screen = Screen::Cutscene {
        kind: 10,
        page: 1,
        t: 3.0,
    };
    app.trans = 0.0;
    app.frame().await;
    export(dir, "rivalry-prefight-rematch").await;

    let _ = rivalry::note_outcome(&hero_id, &rival_id, true);
    if let Some(run) = app.arcade.as_mut() {
        run.rivalry_after = Some(RivalAfter {
            hero: hero_id.clone(),
            rival: rival_id.clone(),
            hero_name: hero_name.clone(),
            rival_name: rival_name.clone(),
            hero_won: true,
            next: RivalNext::Results { winner: 0, cur: 0 },
        });
    }
    app.screen = Screen::Cutscene {
        kind: RIVAL_AFTER,
        page: 0,
        t: 0.8,
    };
    app.trans = 0.0;
    for _ in 0..20 {
        app.frame().await;
        next_frame().await;
    }
    app.screen = Screen::Cutscene {
        kind: RIVAL_AFTER,
        page: 0,
        t: 0.8,
    };
    app.trans = 0.0;
    app.frame().await;
    export(dir, "rivalry-postfight-choice").await;

    let _ = rivalry::set_bond(&hero_id, &rival_id, rivalry::Bond::Respect);
    let boss = find(app, "oboro");
    app.sel = (hero, boss, st);
    app.screen = Screen::Cutscene {
        kind: 2,
        page: 4,
        t: 1.0,
    };
    app.trans = 0.0;
    for _ in 0..20 {
        app.frame().await;
        next_frame().await;
    }
    app.screen = Screen::Cutscene {
        kind: 2,
        page: 5,
        t: 1.0,
    };
    app.trans = 0.0;
    app.frame().await;
    export(dir, "rivalry-ending-epilogue").await;
}
