use super::screen;
use crate::app::{App, Mode, Screen};
use crate::modes::boss_rush::{BossRushRun, Phase};
use crate::shots::find;

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    app.mode = Mode::BossRush;
    app.sel.0 = hero;
    app.session = None;
    app.team = None;
    app.replaying = None;

    // Build a run from the actual final bosses present in the roster.
    let mut bosses = Vec::new();
    for id in crate::boss::FINAL_BOSSES {
        if let Some(i) = (0..app.reg.chars.len()).find(|&i| {
            let c = &app.reg.chars[i];
            !c.broken.get() && crate::boss::clean_id(&c.id) == id
        }) {
            bosses.push((i, (*id).to_string()));
        }
    }
    if bosses.is_empty() {
        for i in 0..app.reg.chars.len().min(3) {
            if !app.reg.chars[i].broken.get() {
                bosses.push((i, app.reg.chars[i].id.clone()));
            }
        }
    }

    // Ladder start: first boss, full life.
    let mut run = BossRushRun::new(&bosses);
    run.life = 1.0;
    crate::app::boss_rush::set_run(Some(run.clone()));
    app.screen = Screen::BossRush { t: 1.0 };
    screen(app, dir, "boss-rush-ladder", 45).await;

    // Mid-run: two bosses down, carried damage, harder modifier visible.
    let mut mid = BossRushRun::new(&bosses);
    if mid.total() > 0 {
        mid.won_fight(4200, 0.62, 0.12, 900);
    }
    if mid.total() > 1 {
        mid.won_fight(5100, 0.38, 0.12, 1100);
    }
    mid.score += 9300;
    crate::app::boss_rush::set_run(Some(mid));
    app.screen = Screen::BossRush { t: 1.0 };
    screen(app, dir, "boss-rush-mid-run", 45).await;

    // Defeat: the rush ends here.
    let mut lost = BossRushRun::new(&bosses);
    if lost.total() > 0 {
        lost.won_fight(4200, 0.55, 0.12, 900);
    }
    lost.lost_fight(1800, 700);
    crate::app::boss_rush::set_run(Some(lost));
    app.screen = Screen::BossRush { t: 1.0 };
    screen(app, dir, "boss-rush-defeat", 45).await;

    // Victory: all bosses cleared.
    let mut won = BossRushRun::new(&bosses);
    let n = won.total();
    for i in 0..n {
        let rem = (0.75 - i as f32 * 0.04).max(0.2);
        won.won_fight(3000 + i as i64 * 500, rem, 0.12, 800 + i as u64 * 60);
    }
    if won.phase != Phase::Victory && !won.is_empty() {
        // force victory state for screenshot if roster is tiny
        won.phase = Phase::Victory;
        won.cursor = won.total();
        won.score += 12000;
    }
    crate::app::boss_rush::set_run(Some(won));
    app.screen = Screen::BossRush { t: 1.0 };
    screen(app, dir, "boss-rush-victory", 45).await;

    crate::app::boss_rush::set_run(None);
}
