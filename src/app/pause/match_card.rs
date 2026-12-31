use super::draw_chrome::{CYAN, INK, MUTED};
use super::layout::{Layout, Rect};
use super::skin::{fade, glass, pill};
use crate::app::*;
use crate::ui::hex;

const GOLD: &str = "#ffcc33";

impl App {
    pub(super) fn pause_match_card(&self, lay: &Layout, a: f32) {
        let Some(s) = self.session.as_ref() else {
            return;
        };
        let m = &s.m;
        let ui = &self.ui;
        let f = lay.font;
        let first = lay.slots[0];
        let card = Rect::new(first.x, first.y, lay.slots[3].right() - first.x, first.h);
        glass(ui, card, 14.0, [0.1, 0.2, 0.4], a);
        let mid = card.y + card.h / 2.0;
        let cx = card.x + card.w / 2.0;
        let mine = s.commanded();
        let name_of = |side: usize| {
            Some(mine)
                .filter(|fi| fi.side == side)
                .or_else(|| m.fighters.iter().find(|fi| fi.side == side))
                .map(|fi| crate::i18n::fighter_lines::shown(&fi.def.display_name).to_string())
                .unwrap_or_default()
        };
        let max_w = card.w / 2.0 - 150.0;
        let fit = |text: String| {
            super::labels::truncate_to(&text, max_w, &|t| ui.measure(t, 24.0 * f, true))
        };
        ui.text(
            &fit(name_of(0)),
            card.x + 24.0,
            mid + 8.0 * f,
            24.0 * f,
            fade(hex(INK), a),
            Align::Left,
            true,
        );
        ui.text(
            &fit(name_of(1)),
            card.right() - 24.0,
            mid + 8.0 * f,
            24.0 * f,
            fade(hex(INK), a),
            Align::Right,
            true,
        );
        if m.training {
            let label = crate::i18n::tr3("TREINO", "TRAINING", "ENTRENAMIENTO");
            ui.text(
                label,
                cx,
                mid + 6.0 * f,
                18.0 * f,
                fade(hex(CYAN), a),
                Align::Center,
                true,
            );
            return;
        }
        let round = format!(
            "{} {}",
            crate::i18n::tr("ROUND", "ROUND"),
            m.round_no.max(1)
        );
        ui.text(
            &round,
            cx,
            mid - 12.0 * f,
            18.0 * f,
            fade(hex(CYAN), a),
            Align::Center,
            true,
        );
        let to_win = m.rounds_to_win.max(1);
        let sub = format!(
            "{} {}",
            crate::i18n::tr3("Vence quem fizer", "First to", "Gana quien llegue a"),
            to_win
        );
        ui.text(
            &sub,
            cx,
            mid + 22.0 * f,
            14.0 * f,
            fade(hex(MUTED), a),
            Align::Center,
            false,
        );
        let pip = 14.0 * f;
        for side in 0..2usize {
            for i in 0..to_win {
                let won = i < m.wins[side];
                let off = 24.0 * f + (pip + 6.0 * f) * i as f32;
                let x = if side == 0 {
                    cx - 70.0 * f - off - pip
                } else {
                    cx + 70.0 * f + off
                };
                let (top, bot, edge) = if won {
                    (hex(GOLD), hex(GOLD), None)
                } else {
                    (
                        Color::new(0.0, 0.0, 0.0, 0.35),
                        Color::new(0.0, 0.0, 0.0, 0.2),
                        Some(fade(hex(MUTED), 0.7 * a)),
                    )
                };
                pill(
                    ui,
                    Rect::new(x, mid - pip / 2.0, pip, pip),
                    pip * 0.3,
                    fade(top, a),
                    fade(bot, a),
                    edge,
                );
            }
        }
    }
}
