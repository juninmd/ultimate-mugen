use crate::app::arcade::{Ally, ArcadeRun};
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::{find, stage};

const CUTS: [(&str, u8, usize, usize, &[f32]); 8] = [
    ("arrival", 1, 0, 0, &[0.6, 4.0]),
    ("throne", 1, 1, 0, &[0.1, 0.25, 2.5]),
    ("face-off", 1, 4, 0, &[0.5, 1.0, 1.72, 3.0]),
    ("form", 3, 3, 1, &[0.12, 0.4, 0.6, 2.4]),
    ("clash", 4, 0, 1, &[0.47, 0.57, 1.3]),
    ("strike", 5, 0, 1, &[0.3, 0.38, 0.46, 0.85]),
    ("shards", 5, 3, 1, &[0.3, 2.0]),
    ("ending", 2, 4, 1, &[2.0, 3.1, 8.0]),
];

async fn frames(app: &mut App, count: usize) {
    for _ in 0..count {
        app.frame().await;
        next_frame().await;
    }
}

fn place(app: &mut App, boss: usize, rung: usize) {
    let rungs = crate::boss::phases(&app.reg.chars[boss].id);
    app.mode = Mode::Arcade;
    app.session = None;
    app.team = None;
    app.sel = (super::comic_tour::chosen_hero(app), boss, stage(app, "volcano"));
    let mut run = ArcadeRun::at(vec![boss; rungs], rung.min(rungs - 1)).facing(Some(boss));
    run.ally = Ally::Unasked;
    app.arcade = Some(run);
}

async fn climb(app: &mut App, boss: usize) {
    let foes: Vec<usize> = (0..app.reg.chars.len()).filter(|&i| i != app.sel.0 && !app.reg.chars[i].boss).take(8).collect();
    for (rung, foe) in foes.iter().enumerate() {
        app.sel.1 = *foe;
        app.sel.2 = (rung * 3) % app.reg.stages.len().max(1);
        app.arcade = Some(ArcadeRun::at(foes.clone(), rung).facing(Some(boss)));
        super::comic_tour::win(app).await;
    }
}

pub async fn run(app: &mut App, dir: &str) {
    if let Ok(code) = std::env::var("UME_LANG") {
        app.settings.lang = crate::i18n::Lang::from_code(&code);
        crate::i18n::set(app.settings.lang);
    }
    let bosses = std::env::var("UME_FINALE").unwrap_or_else(|_| crate::boss::FINAL_BOSSES[0].to_string());
    let only = std::env::var("UME_CUTS").unwrap_or_default();
    for boss in bosses.split(',') {
        let index = find(app, boss);
        for (name, kind, page, rung, times) in CUTS.iter().filter(|cut| only.is_empty() || only.split(',').any(|name| name == cut.0)) {
            place(app, index, *rung);
            if ["arrival", "ending"].contains(name) {
                climb(app, index).await;
                place(app, index, *rung);
            }
            app.screen = Screen::Cutscene { kind: *kind, page: page.saturating_sub(1), t: 3.0 };
            frames(app, 40).await;
            for at in *times {
                app.screen = Screen::Cutscene { kind: *kind, page: *page, t: *at };
                app.trans = 0.0;
                app.frame().await;
                get_screen_data().export_png(&format!("{dir}/{boss}-{name}-{at:.2}.png"));
                println!("shot {boss}-{name}-{at:.2}");
                next_frame().await;
            }
        }
    }
}
