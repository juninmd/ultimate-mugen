use super::comic_tour::chosen_hero;
use super::{find, screen, stage};
use crate::app::arcade::ArcadeRun;
use crate::app::{App, Mode, Screen, Team};
use crate::gfx::*;
use crate::session::{Pilot, Session};
use ume_engine::ai::Ai;

const OPENING: usize = 60;
const LIMIT: usize = 3600;
const HARD: f32 = 70.0;
const AFTER_HIT: usize = 5;
const AFTER_SUPER: usize = 24;
const AFTER_KO: [usize; 4] = [2, 7, 16, 60];
const HITS_SHOWN: usize = 3;
const FALLS_SHOWN: usize = 2;
const AFTER_FALL: usize = 26;

struct Watch {
    life: Vec<f32>,
    paused: bool,
    fallen: usize,
}

impl Watch {
    fn new(s: &Session) -> Watch {
        Watch {
            life: Self::lives(s),
            paused: false,
            fallen: 0,
        }
    }

    fn lives(s: &Session) -> Vec<f32> {
        s.m.roots().map(|f| f.life).collect()
    }

    fn hard_hit(&mut self, s: &Session) -> bool {
        let now = Self::lives(s);
        let hard = now
            .iter()
            .zip(&self.life)
            .any(|(now, before)| before - now >= HARD);
        self.life = now;
        hard
    }

    fn foe_fell(&mut self, s: &Session) -> bool {
        let now = s.m.roots().filter(|f| f.side == 1 && !f.alive).count();
        let standing = s.m.roots().any(|f| f.side == 1 && f.alive);
        std::mem::replace(&mut self.fallen, now) < now && standing
    }

    fn super_began(&mut self, s: &Session) -> bool {
        let on = s.m.pause.as_ref().is_some_and(|p| p.is_super);
        !std::mem::replace(&mut self.paused, on) && on
    }
}

fn wants(part: &str) -> bool {
    std::env::var("UME_COMIC").map_or(true, |only| only.split(',').any(|name| name == part))
}

fn rival(app: &App, default: &str) -> usize {
    find(
        app,
        &std::env::var("UME_FOE").unwrap_or_else(|_| default.into()),
    )
}

fn step(app: &mut App, ticks: usize) {
    let App {
        session, c, audio, ..
    } = app;
    let Some(s) = session.as_mut() else { return };
    for _ in 0..ticks {
        s.step_visual(c, audio);
    }
}

async fn picture(app: &mut App, dir: &str, name: &str) {
    for last in [false, true] {
        app.screen = Screen::Fight;
        app.draw_session_only();
        if last {
            get_screen_data().export_png(&format!("{dir}/{name}.png"));
            println!("shot {name}");
        }
        next_frame().await;
    }
}

fn automate(app: &mut App) {
    let Some(s) = app.session.as_mut() else {
        return;
    };
    s.pilots[0] = Pilot::Cpu(Ai::new(7, 7));
    for f in s.m.fighters.iter_mut().filter(|f| !f.is_helper) {
        f.power = f.power_max;
        if f.side == 0 {
            f.life *= 0.98;
        }
    }
}

async fn play(app: &mut App, dir: &str, name: &str) -> usize {
    app.start_fight().await;
    step(app, OPENING);
    picture(app, dir, &format!("{name}-0-face-off")).await;
    step(app, OPENING * 2);
    picture(app, dir, &format!("{name}-0-round")).await;
    automate(app);
    let Some(s) = app.session.as_ref() else {
        return 0;
    };
    let mut watch = Watch::new(s);
    let (mut hits, mut supers, mut falls) = (0, 0, 0);
    let weak = usize::from(name != "arcade");
    for tick in 0..LIMIT {
        step(app, 1);
        let Some(s) = app.session.as_mut() else {
            return 0;
        };
        let (hard, super_began, fell) =
            (watch.hard_hit(s), watch.super_began(s), watch.foe_fell(s));
        if s.m.round_state >= 3 {
            break;
        }
        if tick == LIMIT / 3 {
            for f in
                s.m.fighters
                    .iter_mut()
                    .filter(|f| !f.is_helper && f.side == weak)
            {
                f.life = f.life.min(f.life_max * 0.03);
            }
            watch.life = Watch::lives(s);
        }
        if super_began && supers < 2 {
            supers += 1;
            step(app, AFTER_SUPER);
            picture(app, dir, &format!("{name}-1-super-{supers}")).await;
        } else if fell && falls < FALLS_SHOWN {
            falls += 1;
            picture(app, dir, &format!("{name}-2-fall-{falls}-now")).await;
            step(app, AFTER_FALL);
            picture(app, dir, &format!("{name}-2-fall-{falls}")).await;
        } else if hard && hits < HITS_SHOWN {
            hits += 1;
            step(app, AFTER_HIT);
            picture(app, dir, &format!("{name}-2-hit-{hits}")).await;
        }
    }
    app.journey_watch();
    let mut now = 0;
    for at in AFTER_KO {
        step(app, at - now);
        now = at;
        picture(app, dir, &format!("{name}-3-ko-{at:02}")).await;
    }
    let winner = app.session.as_ref().map_or(0, |s| s.m.winner_side);
    println!("{name}: {hits} hits · {supers} supers · {falls} falls · winner {winner}");
    winner.max(0) as usize
}

async fn new_form(app: &mut App, dir: &str, name: &str) {
    app.start_fight().await;
    step(app, OPENING * 3);
    for form in 1..=2 {
        for _ in 0..OPENING * 4 {
            let Some(s) = app.session.as_mut() else {
                return;
            };
            let foe =
                s.m.fighters
                    .iter()
                    .position(|f| f.side == 1 && !f.is_helper)
                    .unwrap_or(0);
            s.m.fighters[foe].power = s.m.fighters[foe].power_max;
            if s.m.fighters[foe].form >= form || s.m.try_transform(foe) {
                break;
            }
            step(app, 1);
        }
        step(app, AFTER_SUPER);
    }
    picture(app, dir, name).await;
}

async fn results(app: &mut App, dir: &str, name: &str, winner: usize) {
    app.screen = Screen::Results { winner, cur: 0 };
    screen(app, dir, name, 60).await;
}

pub async fn run(app: &mut App, dir: &str) {
    if let Ok(code) = std::env::var("UME_LANG") {
        app.settings.lang = crate::i18n::Lang::from_code(&code);
        crate::i18n::set(app.settings.lang);
    }
    let hero = chosen_hero(app);
    if wants("arcade") {
        let foe = rival(app, "shion");
        app.mode = Mode::Arcade;
        app.sel = (hero, foe, stage(app, "dojo"));
        app.arcade = Some(ArcadeRun::at(vec![foe; 3], 0));
        let winner = play(app, dir, "arcade").await;
        results(app, dir, "arcade-4-results", winner).await;
        new_form(app, dir, "arcade-5-new-form").await;
        app.arcade = None;
    }
    if wants("story") {
        app.mode = Mode::Story;
        app.session = None;
        app.story_begin(hero);
        app.story_resume();
        play(app, dir, "story").await;
    }
    if wants("arena") {
        let foe = rival(app, "shion");
        app.mode = Mode::PowerArena;
        app.session = None;
        app.arena.squad = 2;
        app.arena.total = 12;
        app.screen = Screen::ArenaSetup { row: 3 };
        screen(app, dir, "arena-setup", 45).await;
        app.team_n = 2;
        app.team = Some(Team::new(vec![hero, foe], vec![foe, hero, foe, hero], true));
        app.sel = (hero, foe, stage(app, "dojo"));
        let winner = play(app, dir, "arena").await;
        results(app, dir, "arena-4-results", winner).await;
    }
    if wants("boss") {
        let foe = rival(app, "garan");
        app.mode = Mode::Boss;
        app.session = None;
        app.team = None;
        app.boss.squad = 3;
        app.boss.daily = false;
        app.boss.choose_picks(3);
        app.screen = Screen::ArenaSetup { row: 3 };
        screen(app, dir, "boss-setup", 45).await;
        app.boss_begin_pick();
        app.team_pal = vec![1; 3];
        app.team_pick = vec![hero; 3];
        app.boss_launch(foe);
        let winner = play(app, dir, "boss").await;
        results(app, dir, "boss-4-results", winner).await;
    }
}
