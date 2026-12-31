use super::{find, screen, stage};
use crate::app::{arena_limits, App, Mode, Screen, Team};

fn rival_hits(app: &mut App, frames: usize) -> usize {
    let App {
        session, c, audio, ..
    } = app;
    let s = session.as_mut().unwrap();
    let mut hits = 0;
    for _ in 0..frames {
        let before: Vec<f32> = s.m.fighters.iter().map(|f| f.life).collect();
        s.step_visual(c, audio);
        for (i, f) in
            s.m.fighters
                .iter()
                .enumerate()
                .filter(|(_, f)| !f.is_helper && f.side == 1)
        {
            let by = s.m.idx(f.ghv.attacker_id).map(|a| s.m.fighters[a].faction);
            if before.get(i).is_some_and(|&l| f.life < l)
                && by.is_some_and(|t| t != 0 && t != f.faction)
            {
                hits += 1;
            }
        }
    }
    hits
}

fn gather(app: &mut App) {
    let s = app.session.as_mut().unwrap();
    let center = s.m.fighters[0].pos.x;
    let foes: Vec<usize> = (0..s.m.fighters.len())
        .filter(|&i| !s.m.fighters[i].is_helper && s.m.fighters[i].side == 1)
        .collect();
    for (k, &i) in foes.iter().enumerate() {
        let f = &mut s.m.fighters[i];
        f.pos.x = center + 120.0 + k as f32 * 70.0;
        f.pos.y = 0.0;
        f.ground_level = 0.0;
        f.facing = if k % 2 == 0 { 1.0 } else { -1.0 };
    }
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    app.mode = Mode::PowerArena;
    app.arena.squad = 2;
    app.arena.total = 25;
    app.arena.teams = 3;
    app.arena.ring_out = false;
    app.screen = Screen::ArenaSetup { row: 4 };
    screen(app, dir, "arena-times-setup", 2).await;
    let squad: Vec<usize> = ["kaito", "lian"].iter().map(|id| find(app, id)).collect();
    let pool: Vec<usize> = (0..app.reg.chars.len())
        .filter(|i| !app.reg.chars[*i].mugen && !app.reg.chars[*i].boss && !squad.contains(i))
        .take(arena_limits::pool_cap(squad.len()))
        .collect();
    let foes: Vec<usize> = (0..6).map(|k| pool[k % pool.len()]).collect();
    app.team_n = squad.len();
    app.team = Some(Team::new(squad.clone(), foes.clone(), true));
    app.sel = (squad[0], foes[0], stage(app, "dojo"));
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
    screen(app, dir, "arena-times-start", 1).await;
    gather(app);
    let early = rival_hits(app, 240);
    screen(app, dir, "arena-times-briga", 1).await;
    let late = rival_hits(app, 600);
    screen(app, dir, "arena-times-depois", 1).await;
    let more = rival_hits(app, 900);
    screen(app, dir, "arena-times-placar", 1).await;
    let bout = app.bout_summary(true, "umf:kaito");
    println!(
        "arena-times bout: teams {} · ring outs {}",
        bout.teams, bout.ring_outs
    );
    let m = &app.session.as_ref().unwrap().m;
    println!(
        "arena-times: teams {} · rival hits {} · standing {:?} · kills {}",
        m.arena_teams(),
        early + late + more,
        m.team_standing(),
        m.swarm.as_ref().map_or(0, |s| s.kills)
    );
}
