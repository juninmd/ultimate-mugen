use crate::app::arcade::{ArcadeRun, Hunt};
use crate::app::{App, Mode, Screen};
use crate::session::Pilot;
use crate::shots::{find, stage};
use crate::smoke::ctx::Ctx;
use ume_engine::matchs::GrudgeRule;

const RUNG: usize = 2;
const READING: usize = 80;
const TECHNIQUE_TICKS: usize = 1500;

fn ladder(app: &mut App, foe: usize) {
    let other = usize::from(foe == 0);
    app.arcade = Some(ArcadeRun::at(vec![other, other, foe, other, other], RUNG));
}

async fn page(ctx: &mut Ctx, app: &mut App, name: &str) {
    ctx.check(
        name,
        matches!(app.screen, Screen::Cutscene { .. }),
        "the page opens",
    );
    ctx.shot(app, name, READING).await;
}

fn technique_seen(app: &mut App) -> bool {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else {
        return false;
    };
    s.pilots[1] = Pilot::Replay(vec![0; TECHNIQUE_TICKS], 0);
    (0..TECHNIQUE_TICKS).any(|_| {
        s.step_visual(c, audio);
        s.m.grudge.is_some_and(|grudge| grudge.winding.is_some())
    })
}

pub async fn run(ctx: &mut Ctx, app: &mut App) {
    let kept = std::mem::take(&mut app.nemesis.kept);
    let foe = find(app, "shion");
    app.mode = Mode::Arcade;
    app.team = None;
    app.sel = (find(app, "kaito"), foe, stage(app, "dojo"));
    ladder(app, foe);
    app.start_fight().await;
    let risen = app.nemesis_settles(1);
    ctx.check(
        "a defeat makes a nemesis",
        risen && app.nemesis.kept.list.len() == 1,
        format!("{} kept", app.nemesis.kept.list.len()),
    );
    page(ctx, app, "nemesis-rise").await;
    ladder(app, foe);
    if let Some(run) = app.arcade.as_mut() {
        run.hunt = Some(Hunt {
            foe,
            at: RUNG,
            rule: GrudgeRule::new(0, 2),
            waiting: false,
        });
    }
    ctx.check(
        "the nemesis steps in",
        app.nemesis_steps_in(false),
        "before the versus screen",
    );
    page(ctx, app, "nemesis-ambush").await;
    app.start_fight().await;
    let seen = technique_seen(app);
    ctx.check(
        "the nemesis uses what it learned",
        seen,
        format!("within {TECHNIQUE_TICKS} ticks"),
    );
    app.screen = Screen::Fight;
    ctx.shot(app, "nemesis-fight", 2).await;
    ctx.check(
        "winning is revenge",
        app.nemesis_settles(0),
        "the hunt ends",
    );
    page(ctx, app, "nemesis-revenge").await;
    app.nemesis.kept = kept;
    app.nemesis.kept.save();
    app.arcade = None;
    app.session = None;
}
