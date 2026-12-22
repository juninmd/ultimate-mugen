use super::screen;
use crate::app::player_card_edit::CardEdit;
use crate::app::{App, Screen};
use crate::player_card::Record;

fn seeded() -> Record {
    let mut r = Record::default();
    r.card.name = "Ana".into();
    let plan = [
        ("umf:kaito", "umf:garan", true),
        ("umf:kaito", "umf:volta", true),
        ("umf:kaito", "umf:garan", false),
        ("umf:sylene", "umf:marlow", true),
        ("umf:kaito", "umf:sylene", true),
        ("umf:garan", "umf:kaname", true),
        ("umf:sylene", "umf:volta", false),
        ("umf:kaito", "umf:marlow", true),
        ("umf:kaname", "umf:garan", true),
        ("umf:kaito", "umf:volta", true),
        ("umf:volta", "umf:marlow", false),
        ("umf:sylene", "umf:garan", true),
    ];
    for (fighter, rival, won) in plan {
        r.apply_set(won, fighter, rival);
    }
    r
}

pub(super) async fn run(app: &mut App, dir: &str) {
    app.player = seeded();
    let names = ["card", "lutadores", "partidas", "amigos", "conquistas"];
    for (tab, name) in names.iter().enumerate() {
        app.screen = Screen::PlayerCard { tab };
        screen(app, dir, &format!("ficha-{name}"), 20).await;
    }
    app.screen = Screen::PlayerCard { tab: 0 };
    app.card_edit = Some(CardEdit::open(&app.player.card));
    screen(app, dir, "ficha-editar", 20).await;
    app.card_edit = None;
}
