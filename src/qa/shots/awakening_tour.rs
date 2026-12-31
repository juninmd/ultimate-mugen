use super::{find, screen, stage};
use crate::app::{App, Mode};
use crate::gfx::{next_frame, stats};
use std::time::Instant;

const FIGHTERS: &str = "akio,bruno,byakuren,daichi,garan,haruki,ichigo3d,jin,kaito,kaname,lian,marlow,oboro,shion,suzume,sylene,valdric,volta";
const TIMED_FRAMES: usize = 60;
const MOMENTS: [(&str, usize); 3] = [("burst", 22), ("peak", 26), ("rest", 150)];

fn step(app: &mut App, ticks: usize) {
    for _ in 0..ticks {
        if let Some(s) = app.session.as_mut() {
            for (f, x) in
                s.m.fighters
                    .iter_mut()
                    .filter(|f| !f.is_helper)
                    .zip([-60.0, 130.0])
            {
                f.ctrl = false;
                f.pos.x = x;
            }
            s.step_visual(&mut app.c, &mut app.audio);
        }
    }
}

async fn draw_cost(app: &mut App) -> (f32, usize) {
    let (mut spent, mut vertices) = (0.0, 0);
    for _ in 0..TIMED_FRAMES {
        step(app, 1);
        let start = Instant::now();
        app.draw_session_only();
        spent += start.elapsed().as_secs_f32() * 1000.0;
        next_frame().await;
        vertices += stats().vertices as usize;
    }
    (spent / TIMED_FRAMES as f32, vertices / TIMED_FRAMES)
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let fighters = std::env::var("UME_CHARS").unwrap_or_else(|_| FIGHTERS.into());
    let place = std::env::var("UME_STAGE").unwrap_or_else(|_| "dojo".into());
    for id in fighters.split(',') {
        app.mode = Mode::Watch;
        app.sel = (find(app, id), find(app, "npc_brute"), stage(app, &place));
        app.start_fight().await;
        let Some(s) = app.session.as_mut() else {
            continue;
        };
        let forms = s.m.fighters[0].form_count();
        step(app, 420);
        for _ in 0..90 {
            if app
                .session
                .as_ref()
                .is_some_and(|s| s.m.round_state == 2 && s.m.pause.is_none())
            {
                break;
            }
            step(app, 10);
        }
        step(app, 60);
        for form in 1..=forms {
            if let Some(s) = app.session.as_mut() {
                s.m.pause = None;
                let f = &mut s.m.fighters[0];
                f.power = f.next_form_cost().unwrap_or(0.0);
                f.ctrl = true;
                println!("{id} form {form}: {}", s.m.try_transform(0));
            }
            for (moment, ticks) in MOMENTS {
                step(app, ticks);
                screen(app, dir, &format!("{id}-{form}-{moment}"), 1).await;
            }
            let (ms, vertices) = draw_cost(app).await;
            println!("{id} form {form}: draw {ms:.2} ms, {vertices} vertices");
        }
    }
}
