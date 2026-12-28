use super::events_tour::step;
use super::street_tour::{cap, open};
use crate::app::{App, Mode};
use crate::session::Pilot;
use crate::shots::find;
use crate::story::events::life::{StreetLife, Trouble};
use ume_engine::ai::Ai;

const BEGIN: usize = 40;
const FILM: std::ops::Range<usize> = 0..380;
const FILM_STEP: usize = 5;
const SCENES: [(Trouble, usize, &[usize]); 24] = [
    (Trouble::Vendor, 0, &[130, 250, 330]),
    (Trouble::Bikers, 0, &[60, 100, 118, 136]),
    (Trouble::Chase, 0, &[110, 150, 185, 205]),
    (Trouble::Dog, 0, &[100, 130]),
    (Trouble::Birds, 0, &[130, 175, 215]),
    (Trouble::Cattle, 0, &[190, 250, 330, 352]),
    (Trouble::Rats, 0, &[100, 130]),
    (Trouble::Rain, 0, &[60, 200]),
    (Trouble::Heat, 0, &[60, 200]),
    (Trouble::Bikers, 1, &[118]),
    (Trouble::Chase, 1, &[185]),
    (Trouble::Drone, 1, &[150, 200]),
    (Trouble::Vendor, 1, &[250]),
    (Trouble::Rain, 1, &[200]),
    (Trouble::Monkey, 2, &[130, 170]),
    (Trouble::Boar, 2, &[100, 118]),
    (Trouble::Cattle, 2, &[250, 340]),
    (Trouble::Wind, 2, &[150]),
    (Trouble::Quake, 3, &[105, 134, 150]),
    (Trouble::Heat, 3, &[200]),
    (Trouble::Birds, 3, &[175]),
    (Trouble::Wind, 4, &[150]),
    (Trouble::Cat, 4, &[110]),
    (Trouble::Rats, 4, &[130]),
];

pub async fn run(app: &mut App, dir: &str) {
    let hero = std::env::var("UME_HERO").unwrap_or_else(|_| "kfm".into());
    let index = find(app, &hero);
    app.mode = Mode::Story;
    app.sel.0 = index;
    app.story_begin(index);
    let only = std::env::var("UME_LIFE").unwrap_or_default();
    let film = std::env::var("UME_LIFE_FILM").is_ok();
    for (trouble, stage, ticks) in SCENES {
        if !only.is_empty() && only != trouble.key() {
            continue;
        }
        open(app, stage).await;
        let Some(run) = app.story.clone() else { return };
        let mut events = app.story_events_on(&run, [None, None], false);
        events.life =
            StreetLife::new(run.seed, run.stage, run.wave, run.stage_arena(), false).only(trouble);
        if let Some(s) = app.session.as_mut() {
            s.set_street_events(Some(events));
        }
        if film {
            roll(app, dir, &format!("film-{}-{}", trouble.key(), stage + 1)).await;
            continue;
        }
        let mut now = 0;
        for &tick in ticks {
            step(app, tick + BEGIN - now);
            now = tick + BEGIN;
            cap(
                app,
                dir,
                &format!("life-{}-{}-{tick:03}", trouble.key(), stage + 1),
            )
            .await;
        }
    }
}

async fn roll(app: &mut App, dir: &str, name: &str) {
    for tick in FILM.step_by(FILM_STEP) {
        if let Some(s) = app.session.as_mut() {
            for pilot in s.pilots.iter_mut() {
                *pilot = Pilot::Cpu(Ai::new(8, 9));
            }
        }
        step(app, FILM_STEP);
        cap(app, dir, &format!("{name}-{tick:03}")).await;
    }
}
