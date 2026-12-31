use super::*;
use crate::i18n::tr3;

impl App {
    pub(super) fn simple_controls_sync(&mut self) {
        let touch = self.c.touch.enabled;
        self.c.simple_enabled = [
            self.settings.simple_enabled(0, touch),
            self.settings.simple_enabled(1, touch),
        ];
    }

    pub(super) fn simple_controls_draw(&self) {
        if self.replaying.is_some() || self.session.is_none() {
            return;
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if self.session.as_ref().is_some_and(|s| s.net.is_some()) {
            return;
        }
        let labels: Vec<String> = (0..2)
            .filter(|slot| self.c.simple_enabled[*slot])
            .map(|slot| format!("P{} {}", slot + 1, tr3("SIMPLES", "SIMPLE", "SIMPLE")))
            .collect();
        if labels.is_empty() {
            return;
        }
        let line = labels.join("  ·  ");
        let w = self.ui.measure(&line, 15.0, true) + 36.0;
        let x = (VW - w) / 2.0;
        self.ui.hud_card((x, 112.0, w, 30.0), hex("#3a8cff"), 0.92);
        self.ui.text(
            &line,
            VW / 2.0,
            132.0,
            15.0,
            hex("#bfe0ff"),
            Align::Center,
            true,
        );
    }

    pub(super) fn watch_control_hint_draw(&self) {
        if self.mode != super::mode::Mode::Watch || self.replaying.is_some() {
            return;
        }
        let Some(s) = self.session.as_ref() else {
            return;
        };
        if s.paused {
            return;
        }
        let human = s
            .pilots
            .iter()
            .any(|p| matches!(p, crate::session::Pilot::Human(0)));
        let line = if human {
            tr3(
                "TAB: devolver para CPU",
                "TAB: return to CPU",
                "TAB: devolver a CPU",
            )
        } else {
            tr3(
                "TAB: assumir o controle",
                "TAB: take control",
                "TAB: tomar el control",
            )
        };
        let w = self.ui.measure(line, 15.0, true) + 34.0;
        let x = (VW - w) / 2.0;
        let y = 676.0;
        let accent = if human {
            hex("#6dff9e")
        } else {
            hex("#ffcc33")
        };
        self.ui.hud_card((x, y, w, 30.0), accent, 0.9);
        self.ui
            .text(line, VW / 2.0, y + 20.0, 15.0, WHITE, Align::Center, true);
    }
}

pub(super) fn watch_takeover_toast(human: bool) -> String {
    if human {
        tr3(
            "Você assumiu o controle (Tab para voltar à CPU)",
            "You took control (Tab to return to CPU)",
            "Tomaste el control (Tab para volver a la CPU)",
        )
    } else {
        tr3(
            "CPU retomou o controle",
            "CPU took back control",
            "La CPU retomó el control",
        )
    }
    .to_string()
}
