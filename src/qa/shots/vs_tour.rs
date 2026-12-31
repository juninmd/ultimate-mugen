use super::{find, screen};
use crate::app::{App, Mode, Screen, Team};

const PAIRS: [(&str, &str); 2] = [("kaito", "garan"), ("kaname", "volta")];

pub(super) async fn run(app: &mut App, dir: &str) {
    app.mode = Mode::Cpu;
    if let Ok(code) = std::env::var("UME_LANG") {
        crate::i18n::set(crate::i18n::Lang::from_code(&code));
    }
    for zip in std::env::var("UME_ROSTER_ZIPS")
        .unwrap_or_default()
        .split(':')
        .filter(|zip| !zip.is_empty())
    {
        if let Ok(bytes) = std::fs::read(zip) {
            let _ = app.reg.import_zip(&bytes);
        }
    }
    let asked = std::env::var("UME_CHARS").unwrap_or_default();
    let mut pairs: Vec<(&str, &str)> = asked
        .split(';')
        .filter_map(|pair| pair.split_once(','))
        .collect();
    if pairs.is_empty() {
        pairs = PAIRS.to_vec();
    }
    for (n, (left, right)) in pairs.iter().copied().enumerate() {
        app.sel = (find(app, left), find(app, right), 0);
        app.screen = Screen::Vs { t: 0.0, step: 0 };
        screen(app, dir, &format!("vs-{n}-early"), 30).await;
        app.screen = Screen::Vs { t: 1.7, step: 0 };
        screen(app, dir, &format!("vs-{n}-score"), 4).await;
    }
    if !asked.is_empty() {
        app.sel = (find(app, pairs[0].0), find(app, pairs[0].1), 0);
        app.screen = Screen::Select {
            cur: [app.sel.0, app.sel.1],
            picking: 1,
            picked: [Some(app.sel.0), None],
        };
        app.open_compare([app.sel.0, app.sel.1], 1, 0.0);
        return screen(app, dir, "select-cards", 110).await;
    }
    let squads = [["kaito", "akio", "jin"], ["garan", "volta", "kaname"]]
        .map(|squad| squad.map(|id| find(app, id)).to_vec());
    let (first, second) = (squads[0][0], squads[1][0]);
    let [ours, theirs] = squads;
    app.mode = Mode::TeamSimul;
    app.team = Some(Team::new(ours.clone(), theirs, true));
    (app.sel, app.screen) = ((first, second, 0), Screen::Vs { t: 0.0, step: 0 });
    screen(app, dir, "vs-team-early", 30).await;
    app.screen = Screen::Vs { t: 1.7, step: 0 };
    screen(app, dir, "vs-team-score", 4).await;
    app.team = None;
    (app.team_n, app.team_pick) = (3, ours[..2].to_vec());
    app.screen = Screen::Select {
        cur: [first, second],
        picking: 0,
        picked: [None, None],
    };
    screen(app, dir, "select-team-rating", 60).await;
    app.mode = Mode::Cpu;
    app.team_pick.clear();
    app.screen = Screen::Select {
        cur: [first, second],
        picking: 1,
        picked: [Some(first), None],
    };
    screen(app, dir, "select-rating", 60).await;
    app.open_compare([first, second], 1, 0.0);
    screen(app, dir, "select-cards", 90).await;
}
