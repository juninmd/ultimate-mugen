use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::shots::{find, stage};

pub(super) async fn frames(app: &mut App, count: usize) {
    for _ in 0..count {
        app.frame().await;
        next_frame().await;
    }
}

pub async fn run(app: &mut App, dir: &str) {
    super::cuts_tour::speak(app);
    let boss = std::env::var("UME_FINALE").unwrap_or_else(|_| crate::boss::FINAL_BOSSES[1].to_string());
    let boss_index = find(app, &boss);
    let hero = (0..app.reg.chars.len())
        .find(|&i| {
            let id = crate::boss::clean_id(&app.reg.chars[i].id);
            matches!(id, "kungfu" | "kung_fu_man" | "kfm" | "kung-fu-man")
        })
        .unwrap_or_else(|| super::comic_tour::chosen_hero(app));
    let foe = (0..app.reg.chars.len())
        .find(|&i| i != hero && i != boss_index && !app.reg.chars[i].boss)
        .unwrap_or(boss_index);
    let rungs = crate::boss::phases(&app.reg.chars[boss_index].id);
    let ladder = [vec![foe], vec![boss_index; rungs]].concat();
    app.mode = Mode::Arcade;
    app.boss_progression.clears = 1;
    app.session = None;
    app.team = None;
    app.sel = (hero, boss_index, stage(app, "volcano"));
    app.arcade = Some(ArcadeRun::at(ladder, 1).facing(Some(boss_index)));
    app.screen = Screen::Cutscene { kind: 1, page: 0, t: 0.0 };
    frames(app, 20).await;
    for (name, page, at) in [("taunt", 3usize, 3.8f32), ("reply", 4usize, 3.8f32)] {
        app.screen = Screen::Cutscene { kind: 1, page, t: at };
        app.trans = 0.0;
        app.frame().await;
        get_screen_data().export_png(&format!("{dir}/boss-monologue-{name}.png"));
        println!("shot boss-monologue-{name}");
        next_frame().await;
    }
}
