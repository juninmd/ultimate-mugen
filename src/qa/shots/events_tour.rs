use super::street_tour::{cap, hero, open};
use crate::app::{App, Mode, Screen};
use crate::session::Pilot;
use crate::shots::find;
use crate::story::events::Kind;
use crate::story::STAGES;
use ume_engine::ai::Ai;
use ume_engine::input::k;

const SCENES: [(Kind, usize, &[usize]); 17] = [
    (Kind::Traffic, 0, &[40, 105, 150, 165]),
    (Kind::Traffic, 1, &[105, 150]),
    (Kind::Traffic, 2, &[105, 158]),
    (Kind::Traffic, 3, &[105, 160]),
    (Kind::Traffic, 4, &[105, 155]),
    (Kind::Barrage, 0, &[100, 124, 132]),
    (Kind::Barrage, 1, &[100, 124, 132]),
    (Kind::Barrage, 2, &[100, 124, 132]),
    (Kind::Barrage, 3, &[100, 124, 132]),
    (Kind::Barrage, 4, &[100, 124, 132]),
    (Kind::Ambush, 1, &[40, 100, 170]),
    (Kind::Blackout, 1, &[60, 200]),
    (Kind::Bomb, 0, &[60, 500, 722, 740]),
    (Kind::Reinforce, 2, &[100, 440, 500]),
    (Kind::Drums, 3, &[40, 160]),
    (Kind::Captive, 0, &[60, 220, 320]),
    (Kind::Rival, 3, &[60, 125, 260, 300]),
];

pub(super) fn step(app: &mut App, ticks: usize) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    for _ in 0..ticks {
        if let Some(f) = hero(s) {
            f.life = f.life.max(f.life_max * 0.3);
        }
        s.step_visual(c, audio);
    }
}

fn nudge(app: &mut App, kind: Kind, tick: usize) {
    let Some(s) = app.session.as_mut() else {
        return;
    };
    match (kind, tick) {
        (Kind::Captive, 60) => {
            s.m.objects
                .breakables
                .iter_mut()
                .filter(|b| b.height == 80.0)
                .for_each(|b| {
                    b.fuse = 60;
                })
        }
        (Kind::Rival, 260) => {
            if let Some(f) = s.m.fighters.last_mut() {
                f.life = f.life_max * 0.4;
            }
        }
        _ => {}
    }
}

pub async fn run(app: &mut App, dir: &str) {
    let index = find(
        app,
        &std::env::var("UME_HERO").unwrap_or_else(|_| "kfm".into()),
    );
    app.mode = Mode::Story;
    app.sel.0 = index;
    app.story_begin(index);
    if std::env::var("UME_EVENTS_PLAY").is_ok() {
        return play_through(app, dir).await;
    }
    let only = std::env::var("UME_EVENT").unwrap_or_default();
    for (kind, stage, ticks) in SCENES {
        if !only.is_empty() && only != kind.key() {
            continue;
        }
        open(app, stage.min(STAGES.len() - 1)).await;
        let Some(run) = app.story.clone() else { return };
        let events = app.story_events_on(&run, [Some(kind), None], false);
        if let Some(s) = app.session.as_mut() {
            s.set_street_events(Some(events));
            s.m.objects
                .breakables
                .retain(|b| b.blast_radius == 0.0 && b.height < 80.0);
        }
        let mut now = 0;
        for &tick in ticks {
            step(app, tick - now);
            now = tick;
            cap(
                app,
                dir,
                &format!("event-{}-{}-{tick:03}", kind.key(), stage + 1),
            )
            .await;
            nudge(app, kind, tick);
        }
    }
    road_signs(app, dir).await;
}

async fn road_signs(app: &mut App, dir: &str) {
    open(app, 0).await;
    for (name, lane) in [("upper", -26.0), ("lower", 20.0)] {
        let Some(mut run) = app.story.clone() else {
            return;
        };
        run.wave = 1;
        let events = app.story_events_on(&run, [Some(Kind::Traffic), Some(Kind::Bomb)], true);
        let Some(s) = app.session.as_mut() else {
            return;
        };
        s.set_street_events(Some(events));
        s.m.lanes.gate = true;
        if let Some(f) = hero(s) {
            f.lane = lane;
        }
        step(app, 4);
        cap(app, dir, &format!("event-roads-{name}")).await;
    }
}

const WAVE_LIMIT: usize = 60 * 90;

fn cross_the_gate(app: &mut App, lower: bool) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    let way = if lower { k::LANE_DOWN } else { k::LANE_UP };
    s.pilots[0] = Pilot::Replay(
        [vec![k::MOTION | way; 50], vec![k::MOTION | k::R; 900]].concat(),
        0,
    );
    for _ in 0..900 {
        s.step_visual(c, audio);
        if !s.m.lanes.gate && !s.m.is_lane_scrolling() {
            break;
        }
    }
    s.pilots[0] = Pilot::Cpu(Ai::new(8, 5));
}

fn fight_on(app: &mut App) -> (usize, Option<usize>) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else {
        return (0, None);
    };
    for tick in 0..WAVE_LIMIT {
        if let Some(f) = hero(s) {
            f.life = f.life.max(f.life_max * 0.5);
        }
        s.step_visual(c, audio);
        if s.over.is_some() {
            return (tick, s.over);
        }
    }
    (WAVE_LIMIT, None)
}

async fn play_through(app: &mut App, dir: &str) {
    for stage in 0..STAGES.len() {
        open(app, stage).await;
        if let Some(s) = app.session.as_mut() {
            for pilot in s.pilots.iter_mut() {
                *pilot = Pilot::Cpu(Ai::new(8, 9));
            }
        }
        for wave in 0..5 {
            if wave > 0 {
                cap(app, dir, &format!("play-{}-{}", stage + 1, wave + 1)).await;
                cross_the_gate(app, wave % 2 == 0);
            }
            let (ticks, winner) = fight_on(app);
            let Some(s) = app.session.as_ref() else { break };
            let report = s
                .events
                .as_ref()
                .map(|e| e.report(&s.m))
                .unwrap_or_default();
            println!("play stage {} wave {} winner {winner:?} ticks {ticks} fighters {} pilots {} {report}", stage + 1, wave + 1, s.m.root_indices().len(), s.pilots.len());
            if winner != Some(0) || !app.story_wave_next(0) || !matches!(app.screen, Screen::Fight)
            {
                break;
            }
        }
    }
}
