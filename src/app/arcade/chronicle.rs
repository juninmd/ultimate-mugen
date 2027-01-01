use super::{App, Screen};
use crate::app::menu_return;
use crate::gfx::*;
use crate::ui::*;

pub(crate) const ARCADE_CHRONICLE: u8 = 220;
const HOLD: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArcadeBout {
    pub foe: usize,
    pub won: bool,
    pub boss: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RunLog { pub bouts: Vec<ArcadeBout>, pub next_menu: bool, pub continues: u8, pub rival_won: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChronicleNext {
    Select,
    Menu,
}

pub(crate) fn rows(record: &[ArcadeBout]) -> (usize, usize) {
    let wins = record.iter().filter(|b| b.won).count();
    let losses = record.len().saturating_sub(wins);
    (wins, losses)
}

pub(crate) fn cleared(record: &[ArcadeBout]) -> bool {
    record.last().is_some_and(|b| b.won && b.boss)
}

impl App {
    pub(crate) fn arcade_record_bout(&mut self, won: bool) {
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        let Some(&foe) = run.ladder.get(run.index) else {
            return;
        };
        let boss = run.boss == Some(foe);
        if run
            .chronicle
            .bouts
            .last()
            .is_some_and(|b| b.foe == foe && b.won == won && b.boss == boss)
        {
            return;
        }
        if !won {
            run.chronicle.continues = run.chronicle.continues.saturating_add(1);
        }
        run.chronicle.bouts.push(ArcadeBout { foe, won, boss });
    }

    pub(crate) fn arcade_show_chronicle(&mut self, next: ChronicleNext) -> bool {
        let Some(run) = self.arcade.as_mut() else {
            return false;
        };
        if run.chronicle.bouts.is_empty() {
            return false;
        }
        run.chronicle.next_menu = matches!(next, ChronicleNext::Menu);
        self.screen = Screen::Cutscene {
            kind: ARCADE_CHRONICLE,
            page: 0,
            t: 0.0,
        };
        true
    }

    pub(crate) fn arcade_chronicle_screen(&mut self, t: f32) {
        let Some(run) = self.arcade.as_ref() else {
            self.arcade_chronicle_done();
            return;
        };
        let record = run.chronicle.bouts.clone();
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
        self.ui.text(
            &hero_name,
            VW / 2.0,
            118.0,
            28.0,
            hero_col,
            Align::Center,
            true,
        );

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
            let mark_col = if bout.won {
                hex("#6ad07a")
            } else {
                hex("#e06a6a")
            };
            let boss_tag = if bout.boss { "  BOSS" } else { "" };
            let label = format!("{:>2}. {}{}", i + 1, name.to_uppercase(), boss_tag);
            self.ui
                .text(&label, list_x, y, 24.0, WHITE, Align::Left, false);
            self.ui
                .text(mark, 980.0, y, 24.0, mark_col, Align::Left, true);
        }
        if start > 0 {
            let more = format!("... +{}", start);
            self.ui.text(
                &more,
                list_x,
                list_y - 28.0,
                18.0,
                hex("#aaaaaa"),
                Align::Left,
                false,
            );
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
            .text(&summary, VW / 2.0, 630.0, 28.0, WHITE, Align::Center, false);

        let hint = crate::i18n::tr3(
            "OK / ENTER para continuar",
            "OK / ENTER to continue",
            "OK / ENTER para continuar",
        );
        let alpha = if t > HOLD { 0.9 } else { 0.2 };
        self.ui.text(
            hint,
            VW / 2.0,
            690.0,
            20.0,
            Color::new(1.0, 1.0, 1.0, alpha),
            Align::Center,
            false,
        );

        let adv = t > HOLD
            && (self.c.pressed(
                crate::controls::nav::OK | crate::controls::nav::START | crate::controls::nav::BACK,
            ) || self.tap_any());
        if adv {
            self.arcade_chronicle_done();
        } else {
            self.screen = Screen::Cutscene {
                kind: ARCADE_CHRONICLE,
                page: 0,
                t: t + 1.0 / 60.0,
            };
        }
    }

    pub(crate) fn arcade_chronicle_done(&mut self) {
        let next_menu = self.arcade.as_ref().is_some_and(|r| r.chronicle.next_menu);
        if next_menu {
            self.arcade_end_run();
            self.screen = Screen::Menu {
                cur: menu_return::slot(),
            };
        } else {
            let screen = self.arcade_return_to_select();
            self.screen = screen;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cleared, rows, ArcadeBout};

    fn bout(foe: usize, won: bool, boss: bool) -> ArcadeBout {
        ArcadeBout { foe, won, boss }
    }

    #[test]
    fn rows_count_wins_and_losses() {
        let record = vec![
            bout(1, true, false),
            bout(2, false, false),
            bout(3, true, true),
        ];
        assert_eq!(rows(&record), (2, 1));
    }

    #[test]
    fn cleared_only_when_last_bout_is_a_won_boss() {
        assert!(cleared(&[bout(1, true, false), bout(9, true, true)]));
        assert!(!cleared(&[bout(1, true, false), bout(9, false, true)]));
        assert!(!cleared(&[bout(1, true, false)]));
        assert!(!cleared(&[]));
    }
}
