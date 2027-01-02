use super::finale_tour::export;
use crate::app::arcade::rivalry::{RivalAfter, RivalNext, RIVAL_AFTER};
use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::modes::rivalry;
use crate::shots::{find, stage};
use crate::story::{campfire, Phase, StoryRun};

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
    let _ = rivalry::mark_debt(&hero_id, &rival_id);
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
    let _ = rivalry::mark_debt(&hero_id, &rival_id);
    let vow_rec = rivalry::clear_debt_grant_vow(&hero_id, &rival_id);
    if let Some(run) = app.arcade.as_mut() {
        run.rivalry_after = Some(RivalAfter {
            hero: hero_id.clone(),
            rival: rival_id.clone(),
            hero_name: hero_name.clone(),
            rival_name: rival_name.clone(),
            hero_won: true,
            debt: vow_rec.debt,
            vow: vow_rec.vow,
            affinity: crate::modes::rivalry::store::affinity(&vow_rec),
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

    let debt_rec = rivalry::mark_debt(&hero_id, &rival_id);
    if let Some(run) = app.arcade.as_mut() {
        run.rivalry_after = Some(RivalAfter {
            hero: hero_id.clone(),
            rival: rival_id.clone(),
            hero_name: hero_name.clone(),
            rival_name: rival_name.clone(),
            hero_won: false,
            debt: debt_rec.debt,
            vow: debt_rec.vow,
            affinity: crate::modes::rivalry::store::affinity(&debt_rec),
            next: RivalNext::Results { winner: 0, cur: 0 },
        });
    }
    app.screen = Screen::Cutscene {
        kind: RIVAL_AFTER,
        page: 0,
        t: 0.8,
    };
    app.trans = 0.0;
    app.frame().await;
    export(dir, "rivalry-vendetta-debt").await;

    let mut run = StoryRun::default();
    run.stage = 1;
    run.phase = Phase::Cleared;
    run.campfire = campfire::DONE;
    run.score = 15200;
    run.life = 0.64;
    app.mode = Mode::Story;
    app.sel = (hero, rival, st);
    app.story = Some(run);
    app.screen = Screen::Story { t: 1.0 };
    for _ in 0..40 {
        app.frame().await;
        next_frame().await;
    }
    app.trans = 0.0;
    app.screen = Screen::Story { t: 1.0 };
    app.frame().await;
    export(dir, "rivalry-rematch-chapter").await;
    app.story = None;
    app.mode = Mode::Arcade;
    app.sel = (hero, rival, st);

    let _ = rivalry::clear_debt_grant_vow(&hero_id, &rival_id);
    let _ = rivalry::set_bond(&hero_id, &rival_id, rivalry::Bond::Respect);
    let boss = find(app, "oboro");
    if let Some(run) = app.arcade.as_mut() {
        run.chronicle.rival_won = true;
        run.chronicle.continues = 2;
        run.rivalry_done = Some(0);
    }
    app.sel = (hero, boss, st);
    app.screen = Screen::Cutscene {
        kind: 2,
        page: 4,
        t: 99.0,
    };
    app.trans = 0.0;
    for _ in 0..20 {
        app.frame().await;
        next_frame().await;
    }
    app.screen = Screen::Cutscene {
        kind: 2,
        page: 4,
        t: 99.0,
    };
    app.trans = 0.0;
    app.frame().await;
    export(dir, "rivalry-ending-epilogue").await;
}
