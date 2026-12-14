use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;
use crate::tournament::{Bracket, Phase, ROUNDS};

const PANEL: (f32, f32, f32, f32) = (56.0, 108.0, 1168.0, 470.0);
const COL_W: f32 = 236.0;
const COL_STEP: f32 = 292.0;
const BOX_H: f32 = 38.0;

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
    PANEL.1 + 68.0 + span * (row * group) as f32 + span * (group as f32 - 1.0) * 0.5 + (span - BOX_H) * 0.5
}

impl App {
    fn bracket_slot(&self, bracket: &Bracket, col: usize, row: usize, accent: Color, pulse: f32) {
        let Some(idx) = bracket.rounds[col][row] else { return };
        let (x, y) = (PANEL.0 + 36.0 + col as f32 * COL_STEP, slot_y(col, row));
        let mine = idx == bracket.player();
        let out = col < ROUNDS && bracket.rounds[col + 1].iter().all(|w| w.is_some_and(|w| w != idx)) && bracket.rounds[col + 1].iter().any(|w| w.is_some());
        let live = col == bracket.round && row < 2 && bracket.phase == Phase::Ready;
        let fill = if mine { accent } else { Color::new(1.0, 1.0, 1.0, if out { 0.05 } else { 0.14 }) };
        self.ui.rect(x, y, COL_W, BOX_H, fill);
        if live {
            self.ui.rect_lines(x - 2.0, y - 2.0, COL_W + 4.0, BOX_H + 4.0, 2.0, Color::new(1.0, 1.0, 1.0, pulse));
        }
        let name = self.reg.chars.get(idx).map_or("?", |c| c.name.as_str()).to_uppercase();
        let ink = if mine { hex("#12051f") } else if out { hex("#6f6890") } else { WHITE };
        let size = self.fit_size(&name, 20.0, 14.0, COL_W - 28.0);
        self.ui.text(&self.fit_label(&name, size, COL_W - 28.0), x + 14.0, y + 26.0, size, ink, Align::Left, true);
    }

    fn bracket_links(&self, col: usize) {
        let size = self.tournament.as_ref().map_or(0, |b| b.rounds[col].len());
        for pair in 0..size / 2 {
            let x = PANEL.0 + 36.0 + col as f32 * COL_STEP + COL_W;
            let (a, b, w) = (slot_y(col, pair * 2) + BOX_H * 0.5, slot_y(col, pair * 2 + 1) + BOX_H * 0.5, slot_y(col + 1, pair) + BOX_H * 0.5);
            let line = Color::new(1.0, 1.0, 1.0, 0.35);
            self.ui.rect(x, a - 1.0, 28.0, 2.0, line);
            self.ui.rect(x, b - 1.0, 28.0, 2.0, line);
            self.ui.rect(x + 27.0, a, 2.0, b - a, line);
            self.ui.rect(x + 27.0, w - 1.0, COL_STEP - COL_W - 27.0, 2.0, line);
        }
    }

    pub(crate) fn tournament_screen(&mut self, dt: f32) {
        let Screen::Tournament { t } = self.screen else { return };
        let Some(bracket) = self.tournament.clone() else {
            self.screen = Screen::Menu { cur: 12 };
            return;
        };
        let accent = hex("#ffcc33");
        let pulse = 0.55 + 0.45 * (t * 5.0).sin().abs();
        crate::screen_art::ScreenArt::Tower.background(&self.ui);
        self.ui.motes(36, 1.1);
        self.ui.adapted_header(tr3("TORNEIO", "TOURNAMENT", "TORNEO"), column_title(bracket.round.min(ROUNDS - 1)), VW);
        let (px, py, pw, ph) = PANEL;
        crate::menu_art::glass(&self.ui, px, py, pw, ph, (t * 3.0).min(1.0));
        for col in 0..=ROUNDS {
            let x = px + 36.0 + col as f32 * COL_STEP;
            self.ui.text(column_title(col), x, py + 44.0, 16.0, accent, Align::Left, true);
            for row in 0..bracket.rounds[col].len() {
                self.bracket_slot(&bracket, col, row, accent, pulse);
            }
            if col < ROUNDS {
                self.bracket_links(col);
            }
        }
        let (title, action, color) = match bracket.phase {
            Phase::Ready => (
                format!("VS {} · CPU {}/8", bracket.foe().and_then(|f| self.reg.chars.get(f)).map_or("CPU", |c| c.name.as_str()).to_uppercase(), bracket.ai_level()),
                tr3("INICIAR LUTA [ENTER]", "START FIGHT [ENTER]", "INICIAR PELEA [ENTER]"),
                accent,
            ),
            Phase::Eliminated => (
                tr3("ELIMINADO", "ELIMINATED", "ELIMINADO").to_string(),
                tr3("VOLTAR AO MENU [ENTER]", "BACK TO MENU [ENTER]", "VOLVER AL MENÚ [ENTER]"),
                hex("#ff5c77"),
            ),
            Phase::Champion => (
                tr3("VOCÊ É O CAMPEÃO!", "YOU ARE THE CHAMPION!", "¡ERES EL CAMPEÓN!").to_string(),
                tr3("VOLTAR AO MENU [ENTER]", "BACK TO MENU [ENTER]", "VOLVER AL MENÚ [ENTER]"),
                hex("#8fe3a8"),
            ),
        };
        self.ui.text_bold(&title, px, py + ph + 52.0, 24.0, color, BLACK, Align::Left);
        let btn = (px + pw - 360.0, py + ph + 18.0, 360.0, 48.0);
        let hot = self.hover_rect(btn.0, btn.1, btn.2, btn.3);
        self.ui.rect(btn.0, btn.1, btn.2, btn.3, Color::new(color.r, color.g, color.b, if hot { 0.95 } else { 0.8 * pulse.max(0.7) }));
        self.ui.text_bold(action, btn.0 + btn.2 * 0.5, btn.1 + 31.0, 18.0, hex("#12051f"), WHITE, Align::Center);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.tournament_quit();
            return;
        }
        if (self.c.pressed(nav::OK | nav::START) && t > 0.25) || self.clicked_rect(btn.0, btn.1, btn.2, btn.3) {
            self.audio.sfx("confirm");
            self.tournament_confirm();
            return;
        }
        self.screen = Screen::Tournament { t: t + dt };
    }
}
