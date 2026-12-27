use super::draw_chrome::{CYAN, INK, MUTED};
use super::input_fit::fit_input_size;
use super::labels::{cost_badge, is_bar_cost, truncate_to};
use super::layout::{Columns, Layout, Rect};
use super::move_list::accent;
use super::skin::{fade, pill};
use crate::app::*;
use crate::ui::{hex, FaceShape};

impl App {
    fn button_width(&self, ch: char, size: f32) -> f32 {
        let bit = match ch {
            'x' => ume_engine::input::k::X,
            'y' => ume_engine::input::k::Y,
            'z' => ume_engine::input::k::Z,
            'a' => ume_engine::input::k::A,
            'b' => ume_engine::input::k::B,
            'c' => ume_engine::input::k::C,
            _ => ume_engine::input::k::S,
        };
        let f = self.c.face(bit);
        match f.shape {
            FaceShape::Round => size,
            _ => (self.ui.measure(f.text, size * 0.62, true) + size * 0.6).max(size),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_move_row(
        &self,
        row: Rect,
        lay: &Layout,
        cols: &Columns,
        entry: &super::rows::MenuMove,
        mv: &ume_engine::chardef::MoveInfo,
        on: bool,
        slot_of: &dyn Fn(&str) -> Option<usize>,
        a: f32,
    ) {
        let ui = &self.ui;
        let f = lay.font;
        let l = lay.list;
        let ra = if entry.ai {
            a * (0.2 + 0.8 * self.pause.ai_open_t.clamp(0.0, 1.0))
        } else {
            a
        };
        let hover =
            self.hover_rect(row.x, row.y, row.w, row.h) && self.hover_rect(l.x, l.y, l.w, l.h);
        let (top, bot) = if on {
            (
                Color::new(0.0, 0.0, 0.0, 0.0),
                Color::new(0.0, 0.0, 0.0, 0.0),
            )
        } else if hover {
            (
                Color::new(1.0, 1.0, 1.0, 0.14),
                Color::new(1.0, 1.0, 1.0, 0.08),
            )
        } else {
            let v = if entry.ai {
                0.03
            } else if row.y as i32 % 2 == 0 {
                0.07
            } else {
                0.04
            };
            (
                Color::new(1.0, 1.0, 1.0, v),
                Color::new(1.0, 1.0, 1.0, v * 0.6),
            )
        };
        pill(ui, row, 7.0, fade(top, ra), fade(bot, ra), None);
        let mid = row.y + row.h / 2.0;
        if let Some(slot) = slot_of(&mv.command) {
            let s = 30.0 * f.min(1.2);
            let bx = l.x + cols.badge_x;
            ui.rect(bx, mid - s / 2.0, s, s, fade(hex(CYAN), ra));
            ui.text(
                &(slot + 1).to_string(),
                bx + s / 2.0,
                mid + 7.0 * f,
                20.0 * f,
                fade(hex("#06202a"), ra),
                Align::Center,
                true,
            );
        }
        ui.rect(
            l.x + cols.name_x - 12.0,
            mid - 4.0 * f,
            6.0,
            8.0 * f,
            fade(hex(accent(entry.category)), 0.85 * ra),
        );
        let name = truncate_to(
            crate::i18n::fighter_lines::shown(&mv.name),
            cols.name_w - 10.0,
            &|s| ui.measure(s, 20.0 * f, false),
        );
        ui.text(
            &name,
            l.x + cols.name_x,
            mid + 7.0 * f,
            20.0 * f,
            fade(hex(INK), ra),
            Align::Left,
            false,
        );
        let base = 28.0 * f.min(1.15);
        let size = fit_input_size(&mv.input, cols.input_w, base, 13.0, &|c, s| {
            self.button_width(c, s)
        });
        ui.input_icons(&mv.input, l.x + cols.input_x, mid + size / 2.0, size, |b| {
            self.c.face(b)
        });
        let cost = cost_badge(mv);
        let tw = ui.measure(&cost, 15.0 * f, true) + 22.0;
        let pr = Rect::new(l.x + cols.cost_right - tw, mid - 14.0 * f, tw, 28.0 * f);
        let (ink, wash) = if mv.cost <= 0.0 {
            (hex(MUTED), Color::new(1.0, 1.0, 1.0, 0.06))
        } else {
            super::glide::cost_colors(is_bar_cost(mv))
        };
        pill(
            ui,
            pr,
            14.0 * f,
            fade(wash, ra),
            fade(Color::new(0.0, 0.0, 0.0, 0.35), ra),
            Some(fade(ink, 0.8 * ra)),
        );
        ui.text(
            &cost,
            pr.x + tw / 2.0,
            mid + 5.5 * f,
            15.0 * f,
            fade(ink, ra),
            Align::Center,
            true,
        );
    }
}
