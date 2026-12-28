use super::draw_chrome::{CYAN, INK, MUTED};
use super::labels::input_heading;
use super::layout::{Columns, Layout, SCROLLBAR_W};
use super::rows::{MenuRows, RowKind};
use super::skin::{clip, fade, unclip};
use crate::app::*;
use crate::ui::hex;
use ume_engine::move_class::MoveCategory;

pub(crate) fn accent(category: MoveCategory) -> &'static str {
    match category {
        MoveCategory::Physical => "#5ee8ff",
        MoveCategory::Energy => "#ffcc33",
    }
}

impl App {
    pub(super) fn pause_moves_list(
        &self,
        lay: &Layout,
        menu: &MenuRows,
        slot_of: &dyn Fn(&str) -> Option<usize>,
        a: f32,
    ) {
        let ui = &self.ui;
        let f = lay.font;
        let l = lay.list;
        let cols = Columns::new(l.w, lay.compact);
        let heading = fade(hex(MUTED), a);
        let hy = lay.heading_y;
        ui.text(
            crate::i18n::tr("GOLPE", "MOVE"),
            l.x + cols.name_x,
            hy,
            14.0 * f,
            heading,
            Align::Left,
            true,
        );
        ui.text(
            input_heading(self.c.glyphs),
            l.x + cols.input_x,
            hy,
            14.0 * f,
            heading,
            Align::Left,
            true,
        );
        ui.text(
            crate::i18n::tr("CUSTO", "COST"),
            l.x + cols.cost_right,
            hy,
            14.0 * f,
            heading,
            Align::Right,
            true,
        );
        if menu.rows.is_empty() {
            ui.text(
                crate::i18n::t("pause.no_moves"),
                l.x + 12.0,
                l.y + 40.0,
                20.0 * f,
                fade(hex(INK), a),
                Align::Left,
                false,
            );
            return;
        }
        clip(ui, l);
        let target_row = if self.pause.ai_focus {
            menu.toggle_row()
        } else {
            menu.move_row(
                self.pause
                    .move_cur
                    .min(menu.visible.len().saturating_sub(1)),
            )
        };
        if let Some(i) = target_row {
            let target = menu.row_rect(lay, i, self.pause.scroll);
            super::glide::highlight(
                ui,
                super::glide::glide("pause.move.x", "pause.move.y", target),
                7.0,
                a * 0.75,
            );
        }
        let max_scroll = menu.max_scroll(lay);
        for i in 0..menu.rows.len() {
            let row = menu.row_rect(lay, i, self.pause.scroll);
            if row.bottom() < l.y - 4.0 || row.y > l.bottom() + 4.0 {
                continue;
            }
            let (kind, _) = menu.rows[i];
            match kind {
                RowKind::Header(section, count) => {
                    self.draw_section_header(row, lay, section, count, a)
                }
                RowKind::AiToggle => {
                    let hover = self.hover_rect(row.x, row.y, row.w, row.h)
                        && self.hover_rect(l.x, l.y, l.w, l.h);
                    self.draw_ai_toggle(row, lay, menu.ai_len, hover, a);
                }
                RowKind::Move { vis, .. } => {
                    if let Some(entry) = menu.visible.get(vis) {
                        let clickable = !self.pause.ai_focus
                            && vis == self.pause.move_cur.min(menu.visible.len() - 1);
                        self.draw_move_row(row, lay, &cols, entry, entry.mv, clickable, slot_of, a);
                    }
                }
            }
        }
        self.list_edge_fade(lay, max_scroll, a);
        unclip();
        self.pause_scrollbar(lay, max_scroll, a);
    }

    fn list_edge_fade(&self, lay: &Layout, max_scroll: f32, a: f32) {
        let l = lay.list;
        let band = 26.0;
        let shade = Color::new(0.03, 0.02, 0.06, 0.85 * a);
        let clear = Color::new(0.03, 0.02, 0.06, 0.0);
        if self.pause.scroll > 0.0 {
            self.ui.gradient_v(l.x, l.y, l.w, band, shade, clear);
        }
        if self.pause.scroll < max_scroll {
            self.ui
                .gradient_v(l.x, l.y + l.h - band, l.w, band, clear, shade);
        }
    }

    fn pause_scrollbar(&self, lay: &Layout, max_scroll: f32, a: f32) {
        if max_scroll <= 0.0 {
            return;
        }
        let l = lay.list;
        let total = l.h + max_scroll;
        let x = l.right() - SCROLLBAR_W + 4.0;
        self.ui
            .rect(x, l.y, 4.0, l.h, Color::new(1.0, 1.0, 1.0, 0.08 * a));
        let thumb = (l.h * l.h / total).max(36.0);
        let ty = l.y + (l.h - thumb) * (self.pause.scroll / max_scroll).clamp(0.0, 1.0);
        self.ui
            .rect(x - 1.0, ty, 6.0, thumb, fade(hex(CYAN), 0.85 * a));
    }
}
