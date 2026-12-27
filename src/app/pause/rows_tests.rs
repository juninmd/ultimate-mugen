use super::*;
use crate::app::pause::layout::Layout;
use crate::app::pause::state::PauseState;
use ume_engine::chardef::{CharDef, MoveInfo};
use ume_engine::move_order::MoveSections;

fn mv(name: &str, command: &str, cost: f32) -> MoveInfo {
    MoveInfo {
        name: name.into(),
        input: "x".into(),
        command: command.into(),
        cost,
        drain: false,
        forms: u32::MAX,
        state: -1,
        description: String::new(),
    }
}

fn sections<'a>(
    a: &'a MoveInfo,
    b: &'a MoveInfo,
    c: &'a MoveInfo,
    e: &'a MoveInfo,
    ai1: &'a MoveInfo,
    ai2: &'a MoveInfo,
) -> MoveSections<'a> {
    MoveSections {
        physical: vec![a, b, c],
        energy: vec![e],
        ai: vec![ai1, ai2],
    }
}

#[test]
fn sections_navigate_toggle_and_never_land_on_headers() {
    let def = CharDef::empty("test");
    let lay = Layout::new(1.0);
    let (a, b, c, e, ai1, ai2) = (
        mv("A", "a", 0.0),
        mv("B", "b", 0.0),
        mv("C", "c", 0.0),
        mv("E", "e", 500.0),
        mv("AI Prueba", "ai_prueba", 0.0),
        mv("AI Dos", "ai_dos", 0.0),
    );
    let sec = sections(&a, &b, &c, &e, &ai1, &ai2);
    let menu = MenuRows::new(&def, &lay, &sec, false);
    let mut st = PauseState::new();
    assert_eq!(menu.visible.len(), 4);
    assert_eq!(menu.item_count(), 5);
    assert!(menu
        .rows
        .iter()
        .any(|(k, _)| matches!(k, RowKind::AiToggle)));
    for _ in 0..3 {
        menu.step(&mut st, 1);
    }
    assert_eq!((st.move_cur, st.ai_focus), (3, false));
    menu.step(&mut st, 1);
    assert!(st.ai_focus && menu.current_item(&st) == 4);
    assert!(menu.toggle_ai(&mut st));
    assert!(st.ai_open && st.ai_focus);
    let menu_open = MenuRows::new(&def, &lay, &sec, true);
    assert_eq!(menu_open.visible.len(), 6);
    assert_eq!(menu_open.item_count(), 7);
    menu_open.step(&mut st, 1);
    assert!(!st.ai_focus && st.move_cur == 4);
    menu_open.step(&mut st, 1);
    assert_eq!((st.move_cur, st.ai_focus), (5, false));
    menu_open.step(&mut st, 1);
    assert_eq!((st.move_cur, st.ai_focus), (0, false));
    menu_open.step(&mut st, -1);
    assert_eq!(st.move_cur, 5);
    assert!(menu_open.toggle_ai(&mut st));
    assert!(!st.ai_open && st.ai_focus && st.move_cur == 3);
    assert_eq!(menu_open.visible.len(), 6);
}

#[test]
fn ai_accordion_disappears_when_there_are_no_ai_moves() {
    let def = CharDef::empty("test");
    let lay = Layout::new(1.0);
    let (a, b, c, e, ai) = (
        mv("A", "a", 0.0),
        mv("B", "b", 0.0),
        mv("C", "c", 0.0),
        mv("E", "e", 500.0),
        mv("AI", "ai", 0.0),
    );
    let sec = MoveSections {
        physical: vec![&a, &b, &c],
        energy: vec![&e],
        ai: vec![],
    };
    let menu = MenuRows::new(&def, &lay, &sec, false);
    let mut st = PauseState::new();
    assert!(!menu
        .rows
        .iter()
        .any(|(k, _)| matches!(k, RowKind::AiToggle)));
    assert_eq!(menu.item_count(), 4);
    assert!(!menu.toggle_ai(&mut st));
    menu.step(&mut st, 1);
    assert_eq!(st.move_cur, 1);
    let _ = ai;
}

#[test]
fn scrolling_follows_the_selected_move_and_the_ai_toggle() {
    let def = CharDef::empty("test");
    let lay = Layout::new(1.0);
    let moves: Vec<MoveInfo> = (0..24)
        .map(|i| mv(&format!("Move {i}"), &format!("m{i}"), 0.0))
        .collect();
    let refs: Vec<&MoveInfo> = moves.iter().collect();
    let ai = mv("AI", "ai", 0.0);
    let sec = MoveSections {
        physical: refs,
        energy: vec![],
        ai: vec![&ai],
    };
    let menu = MenuRows::new(&def, &lay, &sec, false);
    let mut st = PauseState::new();
    assert!(menu.max_scroll(&lay) > 0.0);
    st.move_cur = 23;
    for _ in 0..80 {
        menu.settle_scroll(&mut st, &lay);
    }
    let active = menu.active_row(&st).unwrap();
    let r = menu.row_rect(&lay, active, st.scroll);
    assert!(r.y >= lay.list.y - 0.5 && r.bottom() <= lay.list.bottom() + 0.5);
    let toggle = menu.toggle_row().unwrap();
    st.ai_focus = true;
    for _ in 0..80 {
        menu.settle_scroll(&mut st, &lay);
    }
    let tr = menu.row_rect(&lay, toggle, st.scroll);
    assert!(tr.y >= lay.list.y - 0.5 && tr.bottom() <= lay.list.bottom() + 0.5);
}

#[test]
fn row_rects_stay_ordered_and_inside_the_scroll_range() {
    let def = CharDef::empty("test");
    for scale in [0.5, 0.625, 1.0, 1.5] {
        let lay = Layout::new(scale).with_preview();
        let (a, e, ai) = (mv("A", "a", 0.0), mv("E", "e", 500.0), mv("AI", "ai", 0.0));
        let sec = MoveSections {
            physical: vec![&a],
            energy: vec![&e],
            ai: vec![&ai],
        };
        let menu = MenuRows::new(&def, &lay, &sec, true);
        let mut last = f32::MIN;
        for i in 0..menu.rows.len() {
            let r = menu.row_rect(&lay, i, 0.0);
            assert!(r.y > last && r.h > 0.0, "{scale} row {i}");
            last = r.y;
        }
        let max = menu.max_scroll(&lay);
        let last_row = menu.row_rect(&lay, menu.rows.len() - 1, max);
        assert!(
            last_row.bottom() <= lay.list.bottom() + 0.5 || max == 0.0,
            "{scale}"
        );
    }
}
