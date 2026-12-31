use super::stage;
use crate::app::{arena_limits, App, Mode, Team};
use crate::session::Pilot;
use std::time::Instant;
use ume_engine::input::k;

const BUTTONS: [(&str, u32); 18] = [
    ("U", k::U),
    ("D", k::D),
    ("L", k::L),
    ("R", k::R),
    ("x", k::X),
    ("y", k::Y),
    ("z", k::Z),
    ("a", k::A),
    ("b", k::B),
    ("c", k::C),
    ("s", k::S),
    ("d", k::D2),
    ("w", k::W),
    ("e", k::E),
    ("T", k::T),
    ("tag", k::TAG),
    ("guard", k::GUARD),
    ("taunt", k::TAUNT),
];

#[derive(Debug, PartialEq)]
enum Step {
    Hold(u32, usize),
    Shot(String),
    Power(f32),
    Foe(f32, f32),
    Life(f32),
}

fn bits(keys: &str) -> Option<u32> {
    if keys == "-" {
        return Some(0);
    }
    keys.split('+').try_fold(0, |held, key| {
        BUTTONS
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, bit)| held | bit)
    })
}

fn step(line: &str) -> Option<Step> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
    match *words.first()? {
        "shot" => Some(Step::Shot(words.get(1)?.to_string())),
        "power" => Some(Step::Power(number(1)?)),
        "life" => Some(Step::Life(number(1)?)),
        "foe" => Some(Step::Foe(number(1)?, number(2).unwrap_or(0.0))),
        keys => Some(Step::Hold(bits(keys)?, number(1)? as usize)),
    }
}

fn plan() -> Vec<Step> {
    let text = std::env::var("UME_SCRIPT")
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| step(line).unwrap_or_else(|| panic!("UME_SCRIPT: cannot read `{line}`")))
        .collect()
}

fn fighter(app: &App, id: &str) -> usize {
    app.reg
        .chars
        .iter()
        .position(|c| c.id.ends_with(id))
        .unwrap_or_else(|| panic!("no fighter id ends with `{id}`"))
}

fn choose(app: &mut App) {
    for pack in std::env::var("UME_ROSTER_ZIPS")
        .unwrap_or_default()
        .split(':')
        .filter(|path| !path.is_empty())
    {
        let bytes = std::fs::read(pack).unwrap_or_else(|error| panic!("{pack}: {error}"));
        app.reg
            .import_zip(&bytes)
            .unwrap_or_else(|error| panic!("{pack}: {error}"));
    }
    let names = std::env::var("UME_CHARS").unwrap_or_else(|_| "akio,kaito".into());
    let mut names = names.split(',');
    let (hero, foe) = (
        fighter(app, names.next().unwrap_or("akio")),
        fighter(app, names.next().unwrap_or("kaito")),
    );
    let place = std::env::var("UME_STAGE").unwrap_or_else(|_| "dojo".into());
    app.sel = (hero, foe, stage(app, &place));
    app.team = None;
    app.mode = Mode::Cpu;
    if let Some(slots) = std::env::var("UME_ARENA_SLOTS")
        .ok()
        .and_then(|n| n.parse::<usize>().ok())
    {
        let slots = slots.min(arena_limits::active_cap());
        app.mode = Mode::PowerArena;
        app.arena.squad = 1;
        app.arena.total = slots;
        app.team_n = 1;
        app.team = Some(Team::new(vec![hero], vec![foe; slots], true));
    }
}

fn advance(app: &mut App, held: u32, ticks: usize) -> f32 {
    let App {
        session, c, audio, ..
    } = app;
    let s = session.as_mut().unwrap();
    s.pilots[0] = Pilot::Replay(vec![held | k::PILOT; ticks], 0);
    let mut worst = 0.0f32;
    for _ in 0..ticks {
        let start = Instant::now();
        s.step_visual(c, audio);
        worst = worst.max(start.elapsed().as_secs_f32() * 1000.0);
    }
    worst
}

pub(super) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    choose(app);
    app.start_fight().await;
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for pilot in s.pilots.iter_mut() {
            *pilot = Pilot::Replay(vec![], 0);
        }
        for _ in 0..1800 {
            if s.m.round_state == 2 && s.m.fighters[0].ctrl {
                break;
            }
            s.step_visual(c, audio);
        }
    }
    for step in plan() {
        match step {
            Step::Hold(held, ticks) => {
                let worst = advance(app, held, ticks);
                let fighters = &app.session.as_ref().unwrap().m.fighters;
                let (f, foe) = (
                    &fighters[0],
                    fighters
                        .iter()
                        .find(|f| f.side == 1 && !f.is_helper)
                        .map_or(0.0, |foe| foe.life),
                );
                println!("held {held:>6} for {ticks:>4}: state {} form {} power {:.0} x {:.0} y {:.0}, foe life {foe:.0}, slowest tick {worst:.2} ms", f.state_no, f.form, f.power, f.pos.x, f.pos.y);
            }
            Step::Shot(name) => {
                let start = Instant::now();
                super::snap(app, dir, &name, |a| a.draw_session_only()).await;
                println!(
                    "{name}: two frames in {:.1} ms",
                    start.elapsed().as_secs_f32() * 1000.0
                );
            }
            Step::Power(power) => app.session.as_mut().unwrap().m.fighters[0].power = power,
            Step::Life(life) => app
                .session
                .as_mut()
                .unwrap()
                .m
                .fighters
                .iter_mut()
                .filter(|f| f.side == 1)
                .for_each(|f| (f.life, f.life_max) = (life, life)),
            Step::Foe(distance, height) => {
                let m = &mut app.session.as_mut().unwrap().m;
                let x = m.fighters[0].pos.x + distance;
                if let Some(foe) = m.fighters.iter_mut().find(|f| f.side == 1 && !f.is_helper) {
                    (foe.pos.x, foe.pos.y) = (x, height);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_line_reads_as_buttons_and_ticks() {
        assert_eq!(step("x+y+R 40"), Some(Step::Hold(k::X | k::Y | k::R, 40)));
        assert_eq!(step("- 12"), Some(Step::Hold(0, 12)));
        assert_eq!(step("shot wheel"), Some(Step::Shot("wheel".into())));
        assert_eq!(step("foe 240 -90"), Some(Step::Foe(240.0, -90.0)));
        assert_eq!(step("jump 3"), None);
    }
}
