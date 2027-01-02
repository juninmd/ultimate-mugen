use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;

mod footer;
mod left;
mod outcome;
mod right;
mod series;

const LEFT: (f32, f32, f32, f32) = (56.0, 108.0, 470.0, 540.0);
const RIGHT: (f32, f32, f32, f32) = (558.0, 108.0, 666.0, 540.0);
const FIGHT_BTN: (f32, f32, f32, f32) = (80.0, 574.0, 422.0, 46.0);
const ROW_H: f32 = 52.0;
const LIST_Y: f32 = 300.0;

impl App {
    pub(crate) fn league_screen(&mut self, dt: f32) {
        let Screen::League { t } = self.screen else {
            return;
        };
        let t = t + dt;
        let reveal = (t * 3.0).min(1.0);
        let pulse = 0.72 + 0.28 * (t * 4.5).sin().abs();
        if self.c.pressed(nav::LEFT) {
            self.league_cycle(-1);
        }
        if self.c.pressed(nav::RIGHT) {
            self.league_cycle(1);
        }
        let Some(st) = super::league::state() else {
            self.screen = Screen::Menu {
                cur: super::menu_return::slot(),
            };
            return;
        };
        let tier = st.tier();
        let [tr, tg, tb] = tier.color();
        let accent = Color::new(tr, tg, tb, 1.0);
        let report = super::league::last();
        crate::screen_art::ScreenArt::Tower.background(&self.ui);
        self.ui.motes(40, 1.0);
        let sub = format!("{} · {} LP", tier.label(), st.lp);
        self.ui.adapted_header(
            tr3("LIGA RANKEADA", "RANKED LEAGUE", "LIGA CLASIFICATORIA"),
            &sub,
            VW,
        );
        self.league_left_panel(&st, report, accent, reveal, pulse);
        self.league_right_panel(&st, tier, accent, reveal);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.league_quit();
            return;
        }
        let ok = self.c.pressed(nav::OK | nav::START)
            || self.clicked_rect(FIGHT_BTN.0, FIGHT_BTN.1, FIGHT_BTN.2, FIGHT_BTN.3);
        if ok && t > 0.25 {
            self.audio.sfx("confirm");
            self.league_confirm();
            return;
        }
        self.screen = Screen::League { t };
    }
}
