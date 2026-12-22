use crate::gfx::*;
use crate::ui::{hex, Align};
use std::sync::atomic::{AtomicBool, Ordering};
use ume_engine::matchs::Match;

static ENABLED: AtomicBool = AtomicBool::new(false);

const PANEL_W: f32 = 112.0;
const LINE_H: f32 = 6.6;
const TOP: f32 = 74.0;
const MARGIN: f32 = 4.0;

pub fn set(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    p: &P,
    text: &T,
    s: f32,
    w: f32,
    m: &Match,
) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let tab = crate::session::debug_ctrl::tab();
    super::debug_bars::draw_toolbar(p, text, s, w, m);
    for (slot, x) in [(0usize, MARGIN), (1usize, w - PANEL_W - MARGIN)] {
        let rows = super::debug_tabs::tab_rows(m, slot, tab);
        if rows.is_empty() {
            continue;
        }
        let corner = p(x, TOP);
        draw_rectangle(
            corner.x,
            corner.y,
            PANEL_W * s,
            (rows.len() as f32 * LINE_H + MARGIN) * s,
            Color::new(0.02, 0.02, 0.06, 0.72),
        );
        for (i, row) in rows.iter().enumerate() {
            text(
                row,
                x + 3.0,
                TOP + 3.0 + i as f32 * LINE_H,
                4.2,
                hex("#7ff0ff"),
                Align::Left,
                false,
            );
        }
    }
    let h = w * (ume_engine::matchs::BASE_H / ume_engine::matchs::BASE_W);
    super::debug_bars::draw_console_drawer(p, text, s, w, h, m, tab);
}
