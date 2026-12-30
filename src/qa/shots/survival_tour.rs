use super::{find, screen, stage};
use crate::app::{App, Mode};

fn p1_life(app: &App) -> (f32, f32) {
    app.session
        .as_ref()
        .and_then(|s| s.m.fighters.iter().find(|f| !f.is_helper && f.side == 0))
        .map(|f| (f.life, f.life_max))
        .unwrap_or((0.0, 0.0))
}

async fn carry(app: &mut App, dir: &str, tag: &str, recovery: usize) {
    app.mode = Mode::Survival;
    app.team = None;
    app.replaying = None;
    app.settings.survival_recovery = recovery;
    app.survival_begin(find(app, "kaito"), None);
    app.sel.2 = stage(app, "dojo");
    app.start_fight().await;
    if let Some(s) = app.session.as_mut() {
        if let Some(f) =
            s.m.fighters
                .iter_mut()
                .find(|f| !f.is_helper && f.side == 0)
        {
            f.life = f.life_max * 0.35;
        }
    }
    screen(app, dir, &format!("survival-{tag}-round1-end"), 20).await;
    let (l1, m1) = p1_life(app);
    app.survival_win();
    app.start_fight().await;
    screen(app, dir, &format!("survival-{tag}-round2"), 20).await;
    let (l2, m2) = p1_life(app);
    println!(
        "survival {tag}: round1 {:.1}/{:.1} ({:.2}) -> round2 {:.1}/{:.1} ({:.2})",
        l1,
        m1,
        if m1 > 0.0 { l1 / m1 } else { 0.0 },
        l2,
        m2,
        if m2 > 0.0 { l2 / m2 } else { 0.0 }
    );
    app.session = None;
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    carry(app, dir, "default", 2).await;
    carry(app, dir, "zero", 0).await;
}
