use super::*;
use crate::i18n::t;
use crate::modes::time_attack::{
    format_ms, is_new_record, load_best_ms, save_best_ms, ticks_to_ms,
};

impl App {
    pub(super) fn time_attack_draw(&self) {
        if self.mode != Mode::TimeAttack || self.replaying.is_some() {
            return;
        }
        let Some(s) = self
            .session
            .as_ref()
            .filter(|s| !s.paused && s.vfx.cinema.cutin_t <= 0.0)
        else {
            return;
        };
        let elapsed = ticks_to_ms(s.m.game_time);
        let (w, h) = (220.0, 44.0);
        let (x, y) = (
            (VW - w) / 2.0,
            s.vfx
                .below_banners(if self.c.touch.enabled { 232.0 } else { 186.0 }),
        );
        self.ui.hud_card((x, y, w, h), hex("#7fd8ff"), 1.0);
        self.ui.text(
            t("time_attack.time"),
            x + 14.0,
            y + 18.0,
            12.0,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        self.ui.text(
            &format_ms(elapsed),
            x + 14.0,
            y + 38.0,
            22.0,
            WHITE,
            Align::Left,
            true,
        );
        let best = self
            .time_attack_best_ms
            .map(format_ms)
            .unwrap_or_else(|| t("time_attack.no_record").to_string());
        self.ui.text(
            t("time_attack.best"),
            x + w - 14.0,
            y + 18.0,
            12.0,
            hex("#c3caf0"),
            Align::Right,
            false,
        );
        self.ui.text(
            &best,
            x + w - 14.0,
            y + 38.0,
            18.0,
            hex("#ffcc33"),
            Align::Right,
            true,
        );
    }

    pub(super) fn time_attack_record(&mut self, winner: usize) {
        if self.mode != Mode::TimeAttack || self.time_attack_last_ms.is_some() {
            return;
        }
        let Some(sess) = self.session.as_ref() else {
            return;
        };
        let elapsed = ticks_to_ms(sess.m.game_time);
        self.time_attack_last_ms = Some(elapsed);
        if winner == 0 {
            let name = self
                .reg
                .chars
                .get(self.sel.0)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            let best = load_best_ms(&name);
            if is_new_record(elapsed, best) {
                save_best_ms(&name, elapsed);
                self.time_attack_best_ms = Some(elapsed);
            } else {
                self.time_attack_best_ms = best;
            }
        }
    }

    pub(super) fn time_attack_results_draw(&self) {
        if self.mode != Mode::TimeAttack {
            return;
        }
        let Some(elapsed) = self.time_attack_last_ms else {
            return;
        };
        let (x, y, w, h) = (430.0, 520.0, 420.0, 58.0);
        self.ui.hud_card((x, y, w, h), hex("#7fd8ff"), 1.0);
        self.ui.text(
            t("time_attack.clear"),
            x + 18.0,
            y + 22.0,
            13.0,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        self.ui.text(
            &format_ms(elapsed),
            x + 18.0,
            y + 48.0,
            30.0,
            WHITE,
            Align::Left,
            true,
        );
        let best = self
            .time_attack_best_ms
            .map(format_ms)
            .unwrap_or_else(|| t("time_attack.no_record").to_string());
        self.ui.text(
            t("time_attack.best"),
            x + w - 18.0,
            y + 22.0,
            13.0,
            hex("#c3caf0"),
            Align::Right,
            false,
        );
        self.ui.text(
            &best,
            x + w - 18.0,
            y + 48.0,
            24.0,
            hex("#ffcc33"),
            Align::Right,
            true,
        );
        if self.time_attack_best_ms == Some(elapsed) {
            self.ui.text(
                t("time_attack.new_record"),
                x + w * 0.5,
                y - 10.0,
                18.0,
                hex("#7dffb0"),
                Align::Center,
                true,
            );
        }
    }
}
