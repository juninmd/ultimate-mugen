use super::draw_chrome::{GOLD, INK, MUTED};
use super::layout::{Layout, Rect};
use super::move_list::accent;
use super::rows::Section;
use super::skin::{fade, pill};
use crate::app::*;
use crate::ui::hex;
use ume_engine::move_class::MoveCategory;

impl App {
    pub(super) fn draw_section_header(
        &self,
        row: Rect,
        lay: &Layout,
        section: Section,
        count: usize,
        a: f32,
    ) {
        let ui = &self.ui;
        let f = lay.font;
        let (label, color) = match section {
            Section::Physical => (
                crate::i18n::tr3("FÍSICO", "PHYSICAL", "FÍSICO"),
                accent(MoveCategory::Physical),
            ),
            Section::Energy => (
                crate::i18n::tr3("ENERGIA", "ENERGY", "ENERGÍA"),
                accent(MoveCategory::Energy),
            ),
        };
        let cy = row.y + row.h / 2.0;
        ui.rect(
            row.x + 2.0,
            cy - 7.0 * f,
            3.0,
            14.0 * f,
            fade(hex(color), 0.85 * a),
        );
        let text = format!("{label} ({count})");
        ui.text(
            &text,
            row.x + 14.0,
            cy + 5.0 * f,
            13.0 * f,
            fade(hex(color), 0.92 * a),
            Align::Left,
            true,
        );
    }

    pub(super) fn draw_ai_toggle(
        &self,
        row: Rect,
        lay: &Layout,
        count: usize,
        hover: bool,
        a: f32,
    ) {
        let ui = &self.ui;
        let f = lay.font;
        let on = self.pause.ai_focus;
        let t = self.pause.ai_open_t.clamp(0.0, 1.0);
        let pill_rect = Rect::new(row.x + 2.0, row.y + 2.0, row.w - 4.0, row.h - 4.0);
        let (top, bot) = if on || hover {
            (
                fade(Color::new(1.0, 1.0, 1.0, 0.12), a),
                fade(Color::new(1.0, 1.0, 1.0, 0.05), a),
            )
        } else {
            (
                fade(Color::new(1.0, 1.0, 1.0, 0.05), a),
                fade(Color::new(1.0, 1.0, 1.0, 0.02), a),
            )
        };
        pill(
            ui,
            pill_rect,
            8.0,
            top,
            bot,
            Some(fade(hex(MUTED), 0.35 * a)),
        );
        let mid = row.y + row.h / 2.0;
        let dir = (1.0 - t, t);
        ui.arrow(
            row.x + 18.0,
            mid,
            14.0 * f,
            dir,
            fade(hex(if on { GOLD } else { MUTED }), a),
        );
        let label = format!(
            "{} ({count})",
            crate::i18n::tr3(
                "Golpes exclusivos da IA",
                "AI-exclusive moves",
                "Golpes exclusivos de la IA"
            )
        );
        ui.text(
            &label,
            row.x + 36.0,
            mid + 5.0 * f,
            15.0 * f,
            fade(hex(if on { INK } else { MUTED }), a),
            Align::Left,
            true,
        );
    }
}
