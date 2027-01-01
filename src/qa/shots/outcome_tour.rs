use crate::app::{App, Mode, Screen};
use crate::gfx::*;
use crate::i18n::{self, Lang};
use crate::shots::find;
use crate::story::{Phase, StoryRun};

async fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.frame().await;
        next_frame().await;
    }
}

async fn cap_screen(app: &mut App, dir: &str, name: &str, warm: usize) {
    frames(app, warm).await;
    app.trans = 0.0;
    app.frame().await;
    get_screen_data().export_png(&format!("{dir}/{name}.png"));
    println!("shot {name}");
    next_frame().await;
}

fn story_run(
    app: &mut App,
    hero: usize,
    stage: usize,
    phase: Phase,
    choices: Vec<u8>,
) -> &mut StoryRun {
    app.mode = Mode::Story;
    app.sel.0 = hero;
    let mut run = StoryRun::default();
    run.stage = stage;
    run.phase = phase;
    run.pacts.choices = choices;
    run.score = 4800 + stage as i64 * 1500;
    run.life = 0.62;
    app.story = Some(run);
    app.story.as_mut().unwrap()
}

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    let prev = i18n::get();

    i18n::set(Lang::En);
    story_run(app, hero, 1, Phase::Cleared, vec![]);
    app.screen = Screen::Story { t: 5.0 };
    cap_screen(app, dir, "pact-summary_before-01-decision-alley", 30).await;

    story_run(app, hero, 1, Phase::Cleared, vec![0, 1, 0]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-01-outcome-choices", 30).await;

    story_run(app, hero, 2, Phase::Cleared, vec![1, 0]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-02-outcome-choices-subway", 30).await;

    story_run(app, hero, 3, Phase::Cleared, vec![1, 0, 0]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-03-outcome-choices-bamboo", 30).await;

    {
        let run = story_run(app, hero, 4, Phase::Intro, vec![0, 1, 0, 0]);
        run.wave = run.stage_def().waves.len();
        run.prefight = 1;
    }
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-04-outcome-full", 30).await;

    story_run(app, hero, 1, Phase::Cleared, vec![0]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-05-outcome-witness", 30).await;

    story_run(app, hero, 4, Phase::Cleared, vec![0, 1, 0, 1]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-06-outcome-max-en", 30).await;

    story_run(app, hero, 1, Phase::Cleared, vec![]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-07-outcome-no-pact-en", 30).await;

    i18n::set(Lang::Pt);
    story_run(app, hero, 1, Phase::Cleared, vec![0, 1, 0]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-08-outcome-choices-pt", 30).await;

    story_run(app, hero, 4, Phase::Cleared, vec![0, 1, 0, 1]);
    app.screen = Screen::Story { t: 2.0 };
    cap_screen(app, dir, "pact-summary_after-09-outcome-max-pt", 30).await;

    i18n::set(prev);
    app.session = None;
}
