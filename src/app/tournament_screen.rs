use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::tournament::{Bracket, Phase, ROUNDS};
use crate::ui::*;

const PANEL: (f32, f32, f32, f32) = (56.0, 108.0, 1168.0, 470.0);
const COL_W: f32 = 236.0;
const COL_STEP: f32 = 292.0;
const BOX_H: f32 = 42.0;
const FACE: f32 = BOX_H;
const CHAMPION_FACE: f32 = 150.0;

fn column_title(col: usize) -> &'static str {
    match col {
        0 => tr3("QUARTAS", "QUARTERFINALS", "CUARTOS"),
        1 => tr3("SEMIFINAL", "SEMIFINAL", "SEMIFINAL"),
        2 => tr3("FINAL", "FINAL", "FINAL"),
        _ => tr3("CAMPEÃO", "CHAMPION", "CAMPEÓN"),
    }
}

fn slot_y(col: usize, row: usize) -> f32 {
    let span = (PANEL.3 - 90.0) / 8.0;
    let group = 1usize << col;
    PANEL.1
        + 68.0
        + span * (row * group) as f32
        + span * (group as f32 - 1.0) * 0.5
        + (span - BOX_H) * 0.5
}

impl App {
    fn bracket_slot(
        &mut self,
        bracket: &Bracket,
        col: usize,
        row: usize,
        accent: Color,
        pulse: f32,
    ) {
        let (x, y) = (PANEL.0 + 36.0 + col as f32 * COL_STEP, slot_y(col, row));
        let Some(idx) = bracket.rounds[col].get(row).copied().flatten() else {
            self.ui
                .rect(x, y, COL_W, BOX_H, Color::new(1.0, 1.0, 1.0, 0.04));
            self.ui
                .rect_lines(x, y, COL_W, BOX_H, 1.0, Color::new(1.0, 1.0, 1.0, 0.14));
            self.ui.text(
                "?",
                x + COL_W * 0.5,
                y + 29.0,
                20.0,
                Color::new(1.0, 1.0, 1.0, 0.25),
                Align::Center,
                true,
            );
            return;
        };
        let mine = idx == bracket.player();
        let out = col < ROUNDS
            && bracket.rounds[col + 1]
                .iter()
                .all(|w| w.is_some_and(|w| w != idx))
            && bracket.rounds[col + 1].iter().any(|w| w.is_some());
        let live = col == bracket.round && row < 2 && bracket.phase == Phase::Ready;
        let fill = if mine {
            alpha(accent, 0.95)
        } else {
            Color::new(0.13, 0.1, 0.24, if out { 0.45 } else { 0.9 })
        };
        self.ui.gradient_v(
            x,
            y,
            COL_W,
            BOX_H,
            fill,
            Color::new(fill.r * 0.72, fill.g * 0.68, fill.b * 0.7, fill.a),
        );
        self.face_tile(idx, x, y, FACE, if out { 0.3 } else { 1.0 });
        self.ui.rect(
            x + FACE,
            y,
            3.0,
            BOX_H,
            if mine {
                WHITE
            } else {
                alpha(accent, if out { 0.15 } else { 0.6 })
            },
        );
        let frame = if live {
            Color::new(1.0, 1.0, 1.0, pulse)
        } else {
            Color::new(1.0, 1.0, 1.0, if out { 0.06 } else { 0.16 })
        };
        let grow = if live { 2.0 } else { 0.0 };
        self.ui.rect_lines(
            x - grow,
            y - grow,
            COL_W + grow * 2.0,
            BOX_H + grow * 2.0,
            if live { 2.0 } else { 1.0 },
            frame,
        );
        let name = self
            .reg
            .chars
            .get(idx)
            .map_or("?", |c| c.name.as_str())
            .to_uppercase();
        let ink = if mine {
            hex("#12051f")
        } else if out {
            hex("#6f6890")
        } else {
            WHITE
        };
        let room = COL_W - FACE - 24.0;
        let size = self.fit_size(&name, 18.0, 12.0, room);
        self.ui.text(
            &self.fit_label(&name, size, room),
            x + FACE + 14.0,
            y + BOX_H * 0.5 + size * 0.36,
            size,
            ink,
            Align::Left,
            true,
        );
    }

    fn bracket_champion(&mut self, bracket: &Bracket, accent: Color, pulse: f32) {
        let x = PANEL.0 + 36.0 + ROUNDS as f32 * COL_STEP + (COL_W - CHAMPION_FACE) * 0.5;
        let y = slot_y(ROUNDS, 0) - CHAMPION_FACE - 18.0;
        let ring = if bracket.champion().is_some() {
            pulse
        } else {
            0.25
        };
        self.ui.rect(
            x - 6.0,
            y - 6.0,
            CHAMPION_FACE + 12.0,
            CHAMPION_FACE + 12.0,
            alpha(accent, 0.18 * ring),
        );
        match bracket.champion() {
            Some(idx) => self.face_tile(idx, x, y, CHAMPION_FACE, 1.0),
            None => {
                self.ui.rect(
                    x,
                    y,
                    CHAMPION_FACE,
                    CHAMPION_FACE,
                    Color::new(0.1, 0.07, 0.2, 0.7),
                );
                self.ui.text(
                    "?",
                    x + CHAMPION_FACE * 0.5,
                    y + CHAMPION_FACE * 0.68,
                    78.0,
                    alpha(accent, 0.35),
                    Align::Center,
                    true,
                );
            }
        }
        self.ui.rect_lines(
            x,
            y,
            CHAMPION_FACE,
            CHAMPION_FACE,
            2.0,
            alpha(accent, 0.35 + 0.6 * ring),
        );
    }

    fn bracket_links(&self, col: usize) {
        let size = self.tournament.as_ref().map_or(0, |b| b.rounds[col].len());
        for pair in 0..size / 2 {
            let x = PANEL.0 + 36.0 + col as f32 * COL_STEP + COL_W;
            let (a, b, w) = (
                slot_y(col, pair * 2) + BOX_H * 0.5,
                slot_y(col, pair * 2 + 1) + BOX_H * 0.5,
                slot_y(col + 1, pair) + BOX_H * 0.5,
            );
            let line = Color::new(1.0, 1.0, 1.0, 0.35);
            self.ui.rect(x, a - 1.0, 28.0, 2.0, line);
            self.ui.rect(x, b - 1.0, 28.0, 2.0, line);
            self.ui.rect(x + 27.0, a, 2.0, b - a, line);
            self.ui
                .rect(x + 27.0, w - 1.0, COL_STEP - COL_W - 27.0, 2.0, line);
        }
    }

    pub(crate) fn tournament_screen(&mut self, dt: f32) {
        let Screen::Tournament { t } = self.screen else {
            return;
        };
        let Some(bracket) = self.tournament.clone() else {
            self.screen = Screen::Menu { cur: 12 };
            return;
        };
        let accent = hex("#ffcc33");
        let pulse = 0.55 + 0.45 * (t * 5.0).sin().abs();
        crate::screen_art::ScreenArt::Tower.background(&self.ui);
        self.ui.motes(36, 1.1);
        self.ui.adapted_header(
            tr3("TORNEIO", "TOURNAMENT", "TORNEO"),
            column_title(bracket.round.min(ROUNDS - 1)),
            VW,
        );
        let (px, py, pw, ph) = PANEL;
        crate::menu_art::glass(&self.ui, px, py, pw, ph, (t * 3.0).min(1.0));
        for col in 0..=ROUNDS {
            let x = px + 36.0 + col as f32 * COL_STEP;
            self.ui.text(
                column_title(col),
                x,
                py + 44.0,
                16.0,
                accent,
                Align::Left,
                true,
            );
            for row in 0..(1usize << (ROUNDS - col)) {
                self.bracket_slot(&bracket, col, row, accent, pulse);
            }
            if col < ROUNDS {
                self.bracket_links(col);
            }
        }
        self.bracket_champion(&bracket, accent, pulse);
        let (title, action, color) = match bracket.phase {
            Phase::Ready => (
                format!(
                    "VS {} · CPU {}/8",
                    bracket
                        .foe()
                        .and_then(|f| self.reg.chars.get(f))
                        .map_or("CPU", |c| c.name.as_str())
                        .to_uppercase(),
                    bracket.ai_level()
                ),
                tr3(
                    "INICIAR LUTA [ENTER]",
                    "START FIGHT [ENTER]",
                    "INICIAR PELEA [ENTER]",
                ),
                accent,
            ),
            Phase::Eliminated => (
                tr3("ELIMINADO", "ELIMINATED", "ELIMINADO").to_string(),
                tr3(
                    "VOLTAR AO MENU [ENTER]",
                    "BACK TO MENU [ENTER]",
                    "VOLVER AL MENÚ [ENTER]",
                ),
                hex("#ff5c77"),
            ),
            Phase::Champion => (
                tr3(
                    "VOCÊ É O CAMPEÃO!",
                    "YOU ARE THE CHAMPION!",
                    "¡ERES EL CAMPEÓN!",
                )
                .to_string(),
                tr3(
                    "VOLTAR AO MENU [ENTER]",
                    "BACK TO MENU [ENTER]",
                    "VOLVER AL MENÚ [ENTER]",
                ),
                hex("#8fe3a8"),
            ),
        };
        self.ui
            .text_bold(&title, px, py + ph + 52.0, 24.0, color, BLACK, Align::Left);
        let btn = (px + pw - 360.0, py + ph + 18.0, 360.0, 48.0);
        let hot = self.hover_rect(btn.0, btn.1, btn.2, btn.3);
        self.slanted_button(btn, action, color, if hot { 1.0 } else { pulse });
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.tournament_quit();
            return;
        }
        if (self.c.pressed(nav::OK | nav::START) && t > 0.25)
            || self.clicked_rect(btn.0, btn.1, btn.2, btn.3)
        {
            self.audio.sfx("confirm");
            self.tournament_confirm();
            return;
        }
        self.screen = Screen::Tournament { t: t + dt };
    }
}
