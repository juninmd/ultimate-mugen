use super::{find, screen, stage};
use crate::app::{App, Mode, Team};
use ume_engine::input::k;

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let hero = find(app, "kaito");
    let mate = find(app, "shion");
    let foe = find(app, "kaito");
    app.mode = Mode::TeamTag;
    app.team = Some(Team::tagged(vec![hero, mate], vec![foe, foe]));
    app.sel = (hero, foe, stage(app, "dojo"));
    app.replaying = None;
    crate::hud::debug_panel::set(true);
    app.start_fight().await;
    let roots = {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        for _ in 0..900 {
            if s.m.round_state == 2 {
                break;
            }
            s.step_visual(c, audio);
        }
        s.m.root_indices()
    };
    let (piloted, last) = {
        let App {
            session, c, audio, ..
        } = app;
        let s = session.as_mut().unwrap();
        s.m.tag_cooldown = [0, 0];
        s.m.tag_switch(roots[0], roots[2]);
        c.touch.bits = k::L;
        for _ in 0..24 {
            s.step_visual(c, audio);
        }
        c.touch.bits = 0;
        let f = &s.m.fighters[roots[2]];
        let last = s.rec.last().and_then(|b| b.get(2).copied()).unwrap_or(0);
        println!(
            "tag-pilot: tagged_in={} bits=0x{last:x} piloted={} human_bits={} state={} anim={} pos_x={:.1}",
            roots[2],
            f.piloted,
            last & k::PILOT != 0,
            f.state_no,
            f.anim_no,
            f.pos.x
        );
        (f.piloted, last)
    };
    screen(app, dir, "tag-pilot-human", 1).await;
    assert!(piloted, "tagged-in partner should be piloted by the human");
    assert_ne!(
        last & k::PILOT,
        0,
        "tagged-in partner lost the human pilot bit"
    );
    assert_ne!(
        last & k::L,
        0,
        "human input did not reach the tagged-in partner"
    );
    crate::hud::debug_panel::set(false);
}
