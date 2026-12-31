use super::screen;
use crate::app::player_card_edit::CardEdit;
use crate::app::{App, Screen};
use crate::player_card::{Bout, Record};

fn seeded() -> Record {
    let mut r = Record::default();
    r.card.name = "Ana".into();
    let plan = [
        ("umf:kaito", "umf:garan", true, "Arcade", 92, "2026-12-25"),
        ("umf:kaito", "umf:volta", true, "Arcade", 78, "2026-12-25"),
        ("umf:kaito", "umf:garan", false, "Versus", 64, "2026-12-25"),
        (
            "umf:sylene",
            "umf:marlow",
            true,
            "Survival",
            121,
            "2026-12-24",
        ),
        (
            "umf:kaito",
            "umf:sylene",
            true,
            "Tournament",
            143,
            "2026-12-24",
        ),
        (
            "umf:garan",
            "umf:kaname",
            true,
            "PowerArena",
            205,
            "2026-12-24",
        ),
        ("umf:sylene", "umf:volta", false, "Tower", 57, "2026-12-23"),
        ("umf:kaito", "umf:marlow", true, "Boss", 168, "2026-12-23"),
        (
            "umf:kaname",
            "umf:garan",
            true,
            "TeamSimul",
            84,
            "2026-12-23",
        ),
        ("umf:kaito", "umf:volta", true, "Versus", 71, "2026-12-22"),
        (
            "umf:volta",
            "umf:marlow",
            false,
            "Survival",
            45,
            "2026-12-22",
        ),
        ("umf:sylene", "umf:garan", true, "Arcade", 110, "2026-12-21"),
    ];
    for (fighter, rival, won, mode, seconds, date) in plan {
        r.apply_set(won, fighter, rival);
        r.set_latest_meta(mode, seconds, date);
    }
    r
}

pub(super) async fn run(app: &mut App, dir: &str) {
    app.player = seeded();
    let (date, seed, roster) = app.daily_key();
    for (fighter, combo, life, mode, seconds) in [
        ("umf:kaito", 7, 80, "Cpu", 70),
        ("umf:sylene", 3, 40, "Arcade", 105),
        ("umf:kaito", 4, 20, "Survival", 132),
    ] {
        let bout = Bout {
            won: true,
            fighter: fighter.into(),
            best_combo: combo,
            life_pct: life,
            seconds,
            ..Bout::default()
        };
        app.player
            .apply_bout(&bout, "umf:garan", &date, seed, &roster);
        app.player.set_latest_meta(mode, seconds, &date);
    }
    let names = [
        "card",
        "desafios",
        "lutadores",
        "partidas",
        "amigos",
        "conquistas",
    ];
    for (tab, name) in names.iter().enumerate() {
        app.screen = Screen::PlayerCard { tab };
        screen(app, dir, &format!("ficha-{name}"), 20).await;
    }
    app.screen = Screen::PlayerCard { tab: 0 };
    app.card_edit = Some(CardEdit::open(&app.player.card));
    screen(app, dir, "ficha-editar", 20).await;
    app.card_edit = None;
    app.screen = Screen::Menu { cur: 9 };
    screen(app, dir, "ficha-menu", 40).await;
}
