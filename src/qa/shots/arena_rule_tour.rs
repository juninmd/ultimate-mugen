use super::{find, screen, stage};
use crate::app::{App, Mode, Screen, Team};
use ume_engine::fighter::HitDefData;

fn launch() -> HitDefData {
    HitDefData {
        attr_state: "S".into(),
        hitflag: "MAFD".into(),
        guardflag: "".into(),
        damage: 1.0,
        ground_vel: [-7.0, 0.0],
        air_vel: [-7.0, -4.0],
        ground_hit_time: 14,
        kill: true,
        p1stateno: -1,
        p2stateno: -1,
        ..Default::default()
    }
}

async fn run_hit(app: &mut App, dir: &str, tag: &str, life_share: f32) {
    {
        let s = app.session.as_mut().unwrap();
        let edge = s.m.arena_half - 150.0;
        let (a, d) = (0, 1);
        s.m.fighters[a].pos.x = edge - 60.0;
        s.m.fighters[a].pos.y = 0.0;
        s.m.fighters[a].facing = 1.0;
        s.m.fighters[d].pos.x = edge;
        s.m.fighters[d].pos.y = 0.0;
        s.m.fighters[d].facing = -1.0;
        s.m.fighters[d].life = s.m.fighters[d].life_max * life_share;
        s.m.apply_hit(a, d, &launch(), (edge, -60.0), None);
    }
    for (n, warm) in [(1, 4), (2, 14), (3, 26)] {
        screen(app, dir, &format!("arena-queda-{tag}-{n}"), warm).await;
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::PowerArena;
    app.arena.squad = 1;
    app.arena.total = 1;
    app.arena.ring_out = true;
    app.screen = Screen::ArenaSetup { row: 3 };
    screen(app, dir, "arena-queda-setup", 2).await;
    let (me, foe) = (find(app, "kaito"), find(app, "shion"));
    app.team_n = 1;
    app.team = Some(Team::new(vec![me], vec![foe], true));
    app.sel = (me, foe, stage(app, "dojo"));
    app.start_fight().await;
    {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..900 {
            if s.m.round_state == 2 && s.m.fighters[0].ctrl {
                break;
            }
            s.step_visual(c, audio);
        }
    }
    screen(app, dir, "arena-queda-start", 1).await;
    run_hit(app, dir, "vida-cheia", 1.0).await;
    run_hit(app, dir, "vida-baixa", 0.08).await;
    screen(app, dir, "arena-queda-fim", 90).await;
    let bout = app.bout_summary(true, "umf:kaito");
    println!(
        "arena-queda bout: teams {} · ring outs {}",
        bout.teams, bout.ring_outs
    );
    let m = &app.session.as_ref().unwrap().m;
    println!(
        "arena-queda: winner {} · p2 alive {} · announce {:?}",
        m.winner_side,
        m.fighters[1].alive,
        m.announce.as_ref().map(|a| a.text.clone())
    );
}
