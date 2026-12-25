use super::confirm::ConfirmLayout;
use super::draw_chrome::{GOLD, INK, MUTED};
use super::labels::truncate_to;
use super::layout::{Layout, Rect};
use super::skin::{fade, pill};
use super::state::Action;
use crate::app::*;
use crate::ui::{hex, VH, VW};

fn texts(action: Action) -> (&'static str, &'static str, &'static str) {
    use crate::i18n::tr3;
    match action {
        Action::Restart => (
            tr3(
                "Reiniciar a luta?",
                "Restart the fight?",
                "¿Reiniciar el combate?",
            ),
            tr3(
                "O progresso desta luta será perdido.",
                "Progress in this fight will be lost.",
                "Se perderá el progreso de este combate.",
            ),
            tr3("Reiniciar", "Restart", "Reiniciar"),
        ),
        Action::Change => (
            tr3(
                "Trocar personagens?",
                "Change fighters?",
                "¿Cambiar luchadores?",
            ),
            tr3(
                "Você vai voltar à seleção de personagens.",
                "You will return to character select.",
                "Volverás a la selección de personajes.",
            ),
            tr3("Trocar", "Change", "Cambiar"),
        ),
        Action::MainMenu => (
            tr3(
                "Sair para o menu principal?",
                "Leave to the main menu?",
                "¿Salir al menú principal?",
            ),
            tr3(
                "A luta atual será encerrada.",
                "The current fight will end.",
                "El combate actual se cerrará.",
            ),
            tr3("Sair", "Leave", "Salir"),
        ),
        _ => (
            tr3("Confirmar?", "Confirm?", "¿Confirmar?"),
            tr3(
                "Esta ação não pode ser desfeita.",
                "This action cannot be undone.",
                "Esta acción no se puede deshacer.",
            ),
            tr3("Confirmar", "Confirm", "Confirmar"),
        ),
    }
}

impl App {
    pub(super) fn pause_confirm_draw(&self, lay: &Layout, a: f32) {
        let Some(action) = self.pause.confirm else {
            return;
        };
        let ui = &self.ui;
        let cl = ConfirmLayout::new(lay);
        let f = lay.font;
        ui.rect(0.0, 0.0, VW, VH, Color::new(0.01, 0.01, 0.04, 0.66 * a));
        pill(
            ui,
            cl.card,
            14.0,
            fade(Color::new(0.1, 0.07, 0.19, 0.98), a),
            fade(Color::new(0.035, 0.025, 0.085, 0.98), a),
            Some(fade(hex("#ff8fa3"), 0.55 * a)),
        );
        ui.gradient_v(
            cl.card.x + 22.0,
            cl.card.y + 1.0,
            cl.card.w - 44.0,
            3.0,
            fade(hex("#ff5c77"), a),
            fade(hex(GOLD), 0.7 * a),
        );
        let (title, desc, ok_label) = texts(action);
        let title = truncate_to(title, cl.card.w - 48.0, &|s| ui.measure(s, 28.0 * f, true));
        ui.text(
            &title,
            cl.card.x + cl.card.w * 0.5,
            cl.card.y + 66.0 * f,
            28.0 * f,
            fade(hex(INK), a),
            Align::Center,
            true,
        );
        let desc = truncate_to(desc, cl.card.w - 56.0, &|s| ui.measure(s, 18.0 * f, false));
        ui.text(
            &desc,
            cl.card.x + cl.card.w * 0.5,
            cl.card.y + 110.0 * f,
            18.0 * f,
            fade(hex(MUTED), a),
            Align::Center,
            false,
        );
        let cancel = crate::i18n::tr3("Cancelar", "Cancel", "Cancelar");
        self.pause_confirm_button(cl.cancel, cancel, !self.pause.confirm_yes, false, f, a);
        self.pause_confirm_button(cl.accept, ok_label, self.pause.confirm_yes, true, f, a);
        let hint = crate::i18n::tr3(
            "Esq/Dir escolher · Enter confirmar · Esc cancelar",
            "Left/Right choose · Enter confirm · Esc cancel",
            "Izq/Der elegir · Enter confirmar · Esc cancelar",
        );
        ui.text(
            hint,
            cl.card.x + cl.card.w * 0.5,
            cl.card.y + 238.0 * f,
            15.0 * f,
            fade(hex(MUTED), 0.9 * a),
            Align::Center,
            false,
        );
    }

    fn pause_confirm_button(
        &self,
        r: Rect,
        label: &str,
        selected: bool,
        danger: bool,
        f: f32,
        a: f32,
    ) {
        let ui = &self.ui;
        let (top, bot, edge, ink) = if selected && danger {
            (
                Color::new(1.0, 0.32, 0.42, 0.95),
                Color::new(0.72, 0.1, 0.22, 0.95),
                Color::new(1.0, 0.88, 0.9, 0.9),
                hex("#ffffff"),
            )
        } else if selected {
            (
                Color::new(0.22, 0.28, 0.55, 0.95),
                Color::new(0.1, 0.14, 0.32, 0.95),
                Color::new(0.75, 0.85, 1.0, 0.9),
                hex(INK),
            )
        } else if danger {
            (
                Color::new(0.35, 0.1, 0.14, 0.55),
                Color::new(0.18, 0.05, 0.08, 0.55),
                Color::new(1.0, 0.4, 0.5, 0.45),
                hex("#ffb3c0"),
            )
        } else {
            (
                Color::new(1.0, 1.0, 1.0, 0.12),
                Color::new(1.0, 1.0, 1.0, 0.06),
                Color::new(1.0, 1.0, 1.0, 0.25),
                hex(INK),
            )
        };
        pill(ui, r, 10.0, fade(top, a), fade(bot, a), Some(fade(edge, a)));
        ui.text(
            label,
            r.x + r.w * 0.5,
            r.y + r.h * 0.5 + 8.0 * f,
            22.0 * f,
            fade(ink, a),
            Align::Center,
            true,
        );
    }
}
