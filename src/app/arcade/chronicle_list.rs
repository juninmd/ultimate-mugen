use super::{cleared, rows};
use super::throne_speech::{self, Legacy};
use crate::app::{App, Screen};
use crate::gfx::*;
use crate::ui::*;

impl App {
    pub(super) fn draw_chronicle_list(&mut self, t: f32) {
        let Some(run) = self.arcade.as_ref() else {
            self.arcade_chronicle_done();
            return;
        };
        let record = run.chronicle.bouts.clone();
        let legacy = Legacy::from_u8(run.chronicle.legacy);
        let (wins, losses) = rows(&record);
        let won = cleared(&record);
        let hero = self.sel.0;
        let hero_name = self
            .reg
            .chars
            .get(hero)
            .map(|c| c.name.to_uppercase())
            .unwrap_or_default();
        let hero_col = self
            .reg
            .chars
            .get(hero)
            .map(|c| rgb(c.color))
            .unwrap_or(WHITE);

        self.ui
            .rect(0.0, 0.0, VW, VH, Color::new(0.02, 0.02, 0.04, 1.0));
        let accent = if won { hex("#f2c14e") } else { hex("#d94a4a") };
        self.ui.rect(0.0, 0.0, VW, 8.0, accent);
        self.ui.rect(0.0, VH - 8.0, VW, 8.0, accent);
        let title = crate::i18n::tr3("CRÔNICA DA CAMPANHA", "WAR CHRONICLE", "CRÓNICA DE CAMPAÑA");
        self.ui
            .text_bold(title, VW / 2.0, 72.0, 54.0, accent, BLACK, Align::Center);
        self.ui
            .text(&hero_name, VW / 2.0, 118.0, 28.0, hero_col, Align::Center, true);

        let stamp = if won {
            crate::i18n::tr3("CONQUISTADO", "CONQUERED", "CONQUISTADO")
        } else {
            crate::i18n::tr3("CAÍDO EM BATALHA", "FALLEN IN BATTLE", "CAÍDO EN BATALLA")
        };
        self.ui
            .text_bold(stamp, VW / 2.0, 170.0, 34.0, accent, BLACK, Align::Center);

        let list_x = 180.0;
        let list_y = 220.0;
        let line_h = 34.0;
        let max_rows = 10usize;
        let total = record.len();
        let start = total.saturating_sub(max_rows);
        for (i, bout) in record.iter().enumerate().skip(start) {
            let row = (i - start) as f32;
            let y = list_y + row * line_h;
            let name = self
                .reg
                .chars
                .get(bout.foe)
                .map(|c| c.name.as_str())
                .unwrap_or("?");
            let mark = if bout.won {
                crate::i18n::tr3("VITÓRIA", "WIN", "VICTORIA")
            } else {
                crate::i18n::tr3("DERROTA", "LOSS", "DERROTA")
            };
            let mark_col = if bout.won { hex("#6ad07a") } else { hex("#e06a6a") };
            let boss_tag = if bout.boss { "  BOSS" } else { "" };
            let label = format!("{:>2}. {}{}", i + 1, name.to_uppercase(), boss_tag);
            self.ui
                .text(&label, list_x, y, 24.0, WHITE, Align::Left, false);
            self.ui
                .text(mark, 980.0, y, 24.0, mark_col, Align::Left, true);
        }
        if start > 0 {
            let more = format!("... +{}", start);
            self.ui
                .text(&more, list_x, list_y - 28.0, 18.0, hex("#aaaaaa"), Align::Left, false);
        }

        let summary = format!(
            "{}: {}   {}: {}",
            crate::i18n::tr3("VITÓRIAS", "WINS", "VICTORIAS"),
            wins,
            crate::i18n::tr3("DERROTAS", "LOSSES", "DERROTAS"),
            losses
        );
        self.ui
            .rect(140.0, 590.0, 1000.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.2));
        self.ui
            .text(&summary, VW / 2.0, 624.0, 28.0, WHITE, Align::Center, false);
        if legacy != Legacy::None {
            let seal = throne_speech::seal_line(&hero_name, legacy);
            self.ui
                .text(&seal, VW / 2.0, 658.0, 20.0, hex("#f2c14e"), Align::Center, true);
        }

        let hint = crate::i18n::tr3(
            "OK / ENTER para continuar",
            "OK / ENTER to continue",
            "OK / ENTER para continuar",
        );
        let alpha_v = if t > super::HOLD { 0.9 } else { 0.2 };
        self.ui.text(
            hint,
            VW / 2.0,
            690.0,
            20.0,
            Color::new(1.0, 1.0, 1.0, alpha_v),
            Align::Center,
            false,
        );

        let adv = t > super::HOLD
            && (self.c.pressed(
                crate::controls::nav::OK | crate::controls::nav::START | crate::controls::nav::BACK,
            ) || self.tap_any());
        if adv {
            self.arcade_chronicle_done();
        } else {
            self.screen = Screen::Cutscene {
                kind: super::ARCADE_CHRONICLE,
                page: 2,
                t: t + 1.0 / 60.0,
            };
        }
    }
}
