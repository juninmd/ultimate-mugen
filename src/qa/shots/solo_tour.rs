use super::screen;
use crate::app::{App, Mode, Screen};

async fn fight(app: &mut App, dir: &str, name: &str) {
    app.start_fight().await;
    let loaded = app.session.is_some() && matches!(app.screen, Screen::Fight);
    let side = |n: usize| {
        app.session
            .as_ref()
            .map(|s| {
                s.m.fighters
                    .iter()
                    .filter(|f| !f.is_helper && f.side == n)
                    .count()
            })
            .unwrap_or(0)
    };
    println!(
        "solo {name}: loaded {loaded} · {} vs {} · {}",
        side(0),
        side(1),
        app.msg
    );
    screen(app, dir, &format!("solo-{name}-fight"), 90).await;
    app.session = None;
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let wait = std::time::Instant::now();
    while app.market.loading_installed() && wait.elapsed().as_secs() < 30 {
        app.market.poll();
        let _ = app.market.apply_to(&mut app.reg);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    println!(
        "solo roster: {:?}",
        app.reg
            .chars
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
    );
    app.screen = Screen::Menu { cur: 6 };
    screen(app, dir, "solo-menu", 40).await;
    app.screen = Screen::Market;
    screen(app, dir, "solo-market", 40).await;
    app.mode = Mode::Cpu;
    app.screen = Screen::Select {
        cur: [0, 0],
        picking: 0,
        picked: [None, None],
    };
    screen(app, dir, "solo-select", 40).await;
    app.sel = (0, 0, 0);
    fight(app, dir, "versus").await;
    app.mode = Mode::Story;
    app.story_begin(0);
    app.story_show_intro();
    screen(app, dir, "solo-story-intro", 40).await;
    app.story_resume();
    fight(app, dir, "story").await;
    app.mode = Mode::Arcade;
    app.sel = (0, 0, 0);
    app.begin_arcade_first_fight();
    fight(app, dir, "arcade").await;
    app.mode = Mode::Survival;
    app.survival_begin(0, None);
    fight(app, dir, "survival").await;
    app.mode = Mode::Tower;
    app.tower_begin(0);
    screen(app, dir, "solo-tower", 40).await;
    fight(app, dir, "tower").await;
    app.mode = Mode::Tournament;
    app.tournament_begin(0);
    screen(app, dir, "solo-tournament", 40).await;
    fight(app, dir, "tournament").await;
    app.mode = Mode::Boss;
    app.boss.squad = 10;
    app.screen = Screen::ArenaSetup { row: 0 };
    screen(app, dir, "solo-boss-setup", 40).await;
    println!(
        "solo boss: daily {:?} · pool {:?}",
        app.daily_boss(),
        app.boss_pool()
    );
    let boss = app.daily_boss().unwrap_or(0);
    app.boss.choose_picks(1);
    app.boss_begin_pick();
    app.team_pal = vec![1];
    app.team_pick = vec![0];
    app.boss_launch(boss);
    fight(app, dir, "boss").await;
}
