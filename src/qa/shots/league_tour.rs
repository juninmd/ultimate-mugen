use super::screen;
use crate::app::league;
use crate::app::{App, Mode, Screen};
use crate::modes::league::{LeagueState, Report, Series, Tier, THRESHOLDS};
use crate::shots::find;

pub async fn run(app: &mut App, dir: &str) {
    let hero = find(app, "kaito");
    app.mode = Mode::League;
    app.sel.0 = hero;
    app.session = None;
    app.team = None;
    app.replaying = None;

    let hub = LeagueState {
        lp: 212,
        wins: 9,
        losses: 4,
        streak: 2,
        best_streak: 5,
        matches: 13,
        series: None,
        opponent: 0,
    };
    league::install(hub.clone(), None);
    app.screen = Screen::League { t: 1.0 };
    screen(app, dir, "league-hub", 45).await;

    let series = LeagueState {
        lp: 899,
        wins: 21,
        losses: 8,
        streak: 3,
        best_streak: 6,
        matches: 29,
        series: Some(Series { wins: 1, losses: 0 }),
        opponent: 1,
    };
    league::install(series, None);
    app.screen = Screen::League { t: 1.0 };
    screen(app, dir, "league-promotion-series", 45).await;

    let gold = LeagueState {
        lp: THRESHOLDS[2],
        wins: 23,
        losses: 8,
        streak: 3,
        best_streak: 6,
        matches: 31,
        series: None,
        opponent: 2,
    };
    let promoted = Report {
        won: true,
        perfect: false,
        lp_delta: 0,
        series_started: false,
        promoted: Some(Tier::Gold),
        series_failed: false,
        floor_protected: false,
        streak: 3,
    };
    league::install(gold, Some(promoted));
    app.screen = Screen::League { t: 1.0 };
    screen(app, dir, "league-promoted", 45).await;

    let floor = LeagueState {
        lp: 0,
        wins: 2,
        losses: 3,
        streak: 0,
        best_streak: 2,
        matches: 5,
        series: None,
        opponent: 3,
    };
    let loss = Report {
        won: false,
        perfect: false,
        lp_delta: 0,
        series_started: false,
        promoted: None,
        series_failed: false,
        floor_protected: true,
        streak: 0,
    };
    league::install(floor, Some(loss));
    app.screen = Screen::League { t: 1.0 };
    screen(app, dir, "league-demotion-shield", 45).await;

    let master = LeagueState {
        lp: THRESHOLDS[5] + 180,
        wins: 58,
        losses: 20,
        streak: 4,
        best_streak: 9,
        matches: 78,
        series: None,
        opponent: 0,
    };
    let master_win = Report {
        won: true,
        perfect: true,
        lp_delta: 42,
        series_started: false,
        promoted: None,
        series_failed: false,
        floor_protected: false,
        streak: 4,
    };
    league::install(master, Some(master_win));
    app.screen = Screen::League { t: 1.0 };
    screen(app, dir, "league-master", 45).await;

    league::set_state(None);
    league::set_last(None);
}
