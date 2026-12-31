use super::draw_chrome::{CYAN, INK, MUTED};
use super::layout::Layout;
use super::skin::{fade, pill};
use super::state::Action;
use crate::app::*;
use crate::ui::hex;

const NOTE_COLUMN: f32 = 0.34;

impl App {
    pub(super) fn pause_actions_list(&self, lay: &Layout, actions: &[Action], a: f32) {
        let ui = &self.ui;
        let f = lay.font;
        let one_line = lay.one_line(actions.len());
        if !actions.is_empty() {
            let target = lay.action_row(self.pause.cur.min(actions.len() - 1), actions.len());
            super::glide::highlight(
                ui,
                super::glide::glide("pause.act.x", "pause.act.y", target),
                10.0,
                a,
            );
        }
        for (i, act) in actions.iter().enumerate() {
            let on = i == self.pause.cur;
            let r = lay.action_row(i, actions.len());
            let (x, y, row_h) = (r.x, r.y, r.h);
            let hover = self.hover_rect(r.x, r.y, r.w, r.h);
            let (top, bot, edge) = if on {
                (
                    Color::new(0.0, 0.0, 0.0, 0.0),
                    Color::new(0.0, 0.0, 0.0, 0.0),
                    None,
                )
            } else if hover {
                (
                    Color::new(1.0, 1.0, 1.0, 0.16),
                    Color::new(1.0, 1.0, 1.0, 0.08),
                    None,
                )
            } else {
                (
                    Color::new(1.0, 1.0, 1.0, 0.08),
                    Color::new(1.0, 1.0, 1.0, 0.04),
                    None,
                )
            };
            pill(ui, r, 10.0, fade(top, a), fade(bot, a), edge);
            let (title, sub) = self.action_text(*act);
            let mid = y + row_h / 2.0;
            let (title_size, note_size) = lay.action_type(row_h, actions.len());
            super::action_icons::draw(ui, *act, x + 32.0, mid, 30.0 * f, a);
            let (title_y, note_at) = if one_line {
                (
                    mid + title_size * 0.32,
                    (x + r.w * NOTE_COLUMN, mid + note_size * 0.34),
                )
            } else {
                (mid - 2.0, (x + 64.0, mid + 20.0 * f))
            };
            ui.text(
                &title,
                x + 64.0,
                title_y,
                title_size,
                fade(hex(INK), a),
                Align::Left,
                false,
            );
            ui.text(
                sub,
                note_at.0,
                note_at.1,
                note_size,
                fade(if on { hex("#ffe3ea") } else { hex(MUTED) }, a),
                Align::Left,
                false,
            );
            let pill_h = (30.0 * f).min(row_h - 4.0);
            if matches!(*act, Action::Hitboxes | Action::InputHistory) {
                let on_off = if *act == Action::Hitboxes {
                    self.session.as_ref().is_some_and(|s| s.r.debug)
                } else {
                    self.settings.input_history
                };
                let (txt, col) = if on_off {
                    ("ON", hex("#3ddc97"))
                } else {
                    ("OFF", hex(MUTED))
                };
                let pr =
                    super::layout::Rect::new(r.right() - 90.0, mid - pill_h * 0.5, 66.0, pill_h);
                pill(
                    ui,
                    pr,
                    7.0,
                    fade(Color::new(0.0, 0.0, 0.0, 0.35), a),
                    fade(Color::new(0.0, 0.0, 0.0, 0.2), a),
                    Some(fade(col, 0.8 * a)),
                );
                ui.text(
                    txt,
                    pr.x + pr.w / 2.0,
                    mid + 6.0 * f,
                    17.0 * f,
                    fade(col, a),
                    Align::Center,
                    true,
                );
            } else if *act == Action::Dummy {
                let pr =
                    super::layout::Rect::new(r.right() - 214.0, mid - pill_h * 0.5, 190.0, pill_h);
                pill(
                    ui,
                    pr,
                    7.0,
                    fade(Color::new(0.0, 0.0, 0.0, 0.35), a),
                    fade(Color::new(0.0, 0.0, 0.0, 0.2), a),
                    Some(fade(hex("#ffcc33"), 0.8 * a)),
                );
                ui.text(
                    crate::i18n::t(self.dummy_plan.label_key()),
                    pr.x + pr.w / 2.0,
                    mid + 6.0 * f,
                    17.0 * f,
                    fade(hex("#ffcc33"), a),
                    Align::Center,
                    true,
                );
            } else if *act == Action::InfiniteTraining {
                let (txt, col) = if self.training_infinite {
                    ("ON", hex("#3ddc97"))
                } else {
                    ("OFF", hex(MUTED))
                };
                let pr =
                    super::layout::Rect::new(r.right() - 90.0, mid - pill_h * 0.5, 66.0, pill_h);
                pill(
                    ui,
                    pr,
                    7.0,
                    fade(Color::new(0.0, 0.0, 0.0, 0.35), a),
                    fade(Color::new(0.0, 0.0, 0.0, 0.2), a),
                    Some(fade(col, 0.8 * a)),
                );
                ui.text(
                    txt,
                    pr.x + pr.w / 2.0,
                    mid + 6.0 * f,
                    17.0 * f,
                    fade(col, a),
                    Align::Center,
                    true,
                );
            } else if *act == Action::TrainingSpeed {
                let label = crate::app::fight_screen::training_speed::label(self.training_speed);
                let pr =
                    super::layout::Rect::new(r.right() - 104.0, mid - pill_h * 0.5, 80.0, pill_h);
                pill(
                    ui,
                    pr,
                    7.0,
                    fade(Color::new(0.0, 0.0, 0.0, 0.35), a),
                    fade(Color::new(0.0, 0.0, 0.0, 0.2), a),
                    Some(fade(hex("#ffcc33"), 0.8 * a)),
                );
                ui.text(
                    label,
                    pr.x + pr.w / 2.0,
                    mid + 5.5 * f,
                    15.0 * f,
                    fade(hex("#ffcc33"), a),
                    Align::Center,
                    true,
                );
            } else if *act == Action::FrameStep {
                let frame = self.session.as_ref().map_or(0, |s| s.m.game_time);
                let pr =
                    super::layout::Rect::new(r.right() - 104.0, mid - pill_h * 0.5, 80.0, pill_h);
                pill(
                    ui,
                    pr,
                    7.0,
                    fade(Color::new(0.0, 0.0, 0.0, 0.35), a),
                    fade(Color::new(0.0, 0.0, 0.0, 0.2), a),
                    Some(fade(hex(CYAN), 0.8 * a)),
                );
                ui.text(
                    &format!("F {frame}"),
                    pr.x + pr.w / 2.0,
                    mid + 5.5 * f,
                    15.0 * f,
                    fade(hex(CYAN), a),
                    Align::Center,
                    true,
                );
            } else {
                ui.arrow(
                    r.right() - 36.0,
                    mid,
                    20.0 * f,
                    (1.0, 0.0),
                    fade(if on { WHITE } else { hex(MUTED) }, a),
                );
            }
        }
    }

    fn action_text(&self, act: Action) -> (String, &'static str) {
        use crate::i18n::{t, tr};
        match act {
            Action::Continue => (
                t("pause.continue").to_string(),
                tr("Voltar para a luta", "Back to the fight"),
            ),
            Action::Restart => (
                t("pause.restart").to_string(),
                tr("Recomeça a partida do zero", "Start the match over"),
            ),
            Action::Change => (
                t("pause.change").to_string(),
                tr(
                    "Volta para a seleção de personagens",
                    "Back to character select",
                ),
            ),
            Action::Dummy => (
                t("pause.dummy").to_string(),
                tr(
                    "Parado, agachado, pulando ou defendendo",
                    "Standing, crouching, jumping or guarding",
                ),
            ),
            Action::InfiniteTraining => (
                crate::i18n::tr3(
                    "Vida e barra infinitas",
                    "Infinite life and meter",
                    "Vida y barra infinitas",
                )
                .to_string(),
                crate::i18n::tr3(
                    "Mantém os dois lutadores sempre com vida e barra de poder cheias",
                    "Keeps both fighters at full life and power meter",
                    "Mantiene a ambos luchadores con vida y barra de poder llenas",
                ),
            ),
            Action::TrainingSpeed => (
                crate::i18n::tr3(
                    "Velocidade do treino",
                    "Training speed",
                    "Velocidad de entrenamiento",
                )
                .to_string(),
                crate::i18n::tr3(
                    "Câmera lenta para estudar golpes (F6)",
                    "Slow motion to study moves (F6)",
                    "Cámara lenta para estudiar golpes (F6)",
                ),
            ),
            Action::ResetPositions => (
                crate::i18n::tr3(
                    "Reiniciar posições",
                    "Reset positions",
                    "Reiniciar posiciones",
                )
                .to_string(),
                crate::i18n::tr3(
                    "Centraliza os lutadores com vida e barra cheias (Backspace)",
                    "Centers both fighters with full life and meter (Backspace)",
                    "Centra a los luchadores con vida y barra llenas (Backspace)",
                ),
            ),
            Action::SaveState => (
                crate::i18n::tr3("Salvar estado", "Save state", "Guardar estado").to_string(),
                crate::i18n::tr3(
                    "Guarda posição, vida e barra para voltar depois (F5)",
                    "Saves position, life and meter to reload later (F5)",
                    "Guarda posición, vida y barra para volver luego (F5)",
                ),
            ),
            Action::LoadState => (
                crate::i18n::tr3("Carregar estado", "Load state", "Cargar estado").to_string(),
                crate::i18n::tr3(
                    "Volta ao snapshot salvo do treino (F9)",
                    "Returns to the saved training snapshot (F9)",
                    "Vuelve a la captura guardada del entrenamiento (F9)",
                ),
            ),
            Action::ResetStats => (
                crate::i18n::tr3(
                    "Zerar estatísticas do treino",
                    "Reset training stats",
                    "Borrar estadísticas de entrenamiento",
                )
                .to_string(),
                crate::i18n::tr3(
                    "Zera o combo atual e o maior combo da sessão",
                    "Clears the current combo and the session's best combo",
                    "Borra el combo actual y el mejor combo de la sesión",
                ),
            ),
            Action::FrameStep => (
                crate::i18n::tr3("Avançar um quadro", "Step one frame", "Avanzar un cuadro")
                    .to_string(),
                crate::i18n::tr3(
                    "Avança a luta pausada em um quadro por vez (.)",
                    "Advances the paused fight one frame at a time (.)",
                    "Avanza la lucha pausada un cuadro por vez (.)",
                ),
            ),
            Action::Tutorial => (
                crate::i18n::tr3("Tutorial guiado", "Guided tutorial", "Tutorial guiado")
                    .to_string(),
                crate::i18n::tr3(
                    "Lições curtas: mover, defender, especial, super",
                    "Short lessons: move, block, special, super",
                    "Lecciones cortas: moverse, defender, especial, súper",
                ),
            ),
            Action::Hitboxes => (
                t("pause.hitboxes").to_string(),
                tr("Mostra caixas de dano e colisão", "Show hit and hurt boxes"),
            ),
            Action::InputHistory => (
                crate::i18n::tr3(
                    "Histórico de inputs",
                    "Input history",
                    "Historial de entradas",
                )
                .to_string(),
                crate::i18n::tr3(
                    "Mostra os últimos comandos no treino",
                    "Shows recent inputs in Training",
                    "Muestra las últimas entradas en Entrenamiento",
                ),
            ),
            Action::Settings => (
                t("pause.settings").to_string(),
                tr("Vídeo, áudio e controles", "Video, audio and controls"),
            ),
            Action::MainMenu => (
                t("pause.menu").to_string(),
                tr("Sai da luta atual", "Leave the current match"),
            ),
        }
    }
}
