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
}
