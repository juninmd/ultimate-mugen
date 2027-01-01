use crate::app::App;
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::campfire::{self, Boon};
use crate::ui::*;

impl App {
    pub(crate) fn story_resume_cleared(&mut self) {
        let done = self
            .story
            .as_ref()
            .is_some_and(|r| r.campfire == crate::story::campfire::DONE);
        if !done && self.story_start_campfire() {
            return;
        }
        if done
            && self
                .story
                .as_ref()
                .is_some_and(|r| {
                crate::story::side_chapter::pending(r, &self.player_char_id()).is_some()
            })
        {
            self.screen = crate::app::Screen::Story { t: 0.0 };
            return;
        }
        if self
            .story
            .as_ref()
            .is_some_and(crate::story::branch::pending)
        {
            self.screen = crate::app::Screen::Story { t: 0.0 };
            return;
        }
        if let Some(run) = self.story.as_mut() {
            run.campfire = 0;
            run.phase = crate::story::Phase::Intro;
        }
        self.screen = crate::app::Screen::Story { t: 0.0 };
    }

    pub(crate) fn story_campfire_active(&self) -> bool {
        self.story.as_ref().is_some_and(campfire::pending)
    }

    pub(crate) fn story_start_campfire(&mut self) -> bool {
        let Some(run) = self.story.as_mut() else {
            return false;
        };
        if run.phase != crate::story::Phase::Cleared || run.campfire != 0 {
            return false;
        }
        campfire::start(run);
        self.screen = crate::app::Screen::Story { t: 0.0 };
        true
    }

    pub(crate) fn story_campfire_page(&mut self, t: f32, dt: f32) -> bool {
        let Some(run) = self.story.clone() else {
            return false;
        };
        let accent = run.stage_accent();
        let accent = Color::new(accent[0], accent[1], accent[2], 1.0);
        let hero = &self.reg.chars[self.sel.0];
        let hero_id = hero.id.strip_prefix("umf:").unwrap_or(&hero.id).to_string();
        let hero_name = hero.name.clone();
        let line = campfire::hero_line(&hero_id, &hero_name);
        let narrator = campfire::narrator_line(run.stage);

        self.ui
            .rect(0.0, 0.0, VW, VH, Color::new(0.04, 0.03, 0.06, 0.96));
        let glow = Color::new(0.95, 0.45, 0.18, 0.18);
        self.ui.rect(0.0, VH - 180.0, VW, 180.0, glow);
        self.ui.text_bold(
            tr3(
                "FOGUEIRA DA ESTRADA",
                "ROADSIDE CAMPFIRE",
                "HOGUERA DEL CAMINO",
            ),
            VW / 2.0,
            96.0,
            42.0,
            accent,
            BLACK,
            Align::Center,
        );
        self.ui.text(
            &hero_name.to_uppercase(),
            VW / 2.0,
            150.0,
            24.0,
            WHITE,
            Align::Center,
            true,
        );
        self.ui
            .adapted_glass(VW / 2.0 - 420.0, 190.0, 840.0, 150.0, accent, 0.9);
        self.ui
            .text(&line, VW / 2.0, 250.0, 24.0, WHITE, Align::Center, false);
        self.ui.text(
            narrator,
            VW / 2.0,
            305.0,
            18.0,
            hex("#d8c9a8"),
            Align::Center,
            false,
        );

        let options = [Boon::Rest, Boon::Sharpen];
        let base_y = 420.0;
        for (i, boon) in options.iter().enumerate() {
            let y = base_y + i as f32 * 92.0;
            let hot = self.tapped_in(VW / 2.0 - 320.0, y - 36.0, 640.0, 72.0);
            let bg = if hot {
                Color::new(0.18, 0.12, 0.10, 0.96)
            } else {
                Color::new(0.08, 0.07, 0.10, 0.92)
            };
            self.ui.rect(VW / 2.0 - 320.0, y - 36.0, 640.0, 72.0, bg);
            self.ui.rect_lines(
                VW / 2.0 - 320.0,
                y - 36.0,
                640.0,
                72.0,
                2.0,
                if hot { accent } else { alpha(accent, 0.55) },
            );
            self.ui.text(
                boon.label(),
                VW / 2.0,
                y,
                28.0,
                if hot { accent } else { WHITE },
                Align::Center,
                true,
            );
            self.ui.text(
                boon.desc(),
                VW / 2.0,
                y + 24.0,
                16.0,
                hex("#cfc7b8"),
                Align::Center,
                false,
            );
        }

        let choice = if self.c.pressed(nav::UP) || self.c.pressed(nav::LEFT) {
            Some(Boon::Rest)
        } else if self.c.pressed(nav::DOWN) || self.c.pressed(nav::RIGHT) {
            Some(Boon::Sharpen)
        } else if self.tapped_in(VW / 2.0 - 320.0, base_y - 36.0, 640.0, 72.0) {
            Some(Boon::Rest)
        } else if self.tapped_in(VW / 2.0 - 320.0, base_y + 92.0 - 36.0, 640.0, 72.0) {
            Some(Boon::Sharpen)
        } else if t > 0.35 && self.c.pressed(nav::OK | nav::START) {
            Some(Boon::Rest)
        } else {
            None
        };

        if let Some(boon) = choice {
            if let Some(run) = self.story.as_mut() {
                campfire::apply(run, boon);
            }
            self.audio.sfx("confirm");
            self.save_story_progress();
            self.story_resume();
            return true;
        }
        if self.c.pressed(nav::BACK) {
            if let Some(run) = self.story.as_mut() {
                campfire::finish(run);
            }
            self.save_story_progress();
            self.audio.sfx("back");
            self.story_resume();
            return true;
        }
        self.ui.text(
            tr3(
                "Cima/baixo ou toque escolhe · Enter confirma · Esc pula",
                "Up/down or tap to choose · Enter confirms · Esc skips",
                "Arriba/abajo o toca para elegir · Enter confirma · Esc salta",
            ),
            VW / 2.0,
            690.0,
            16.0,
            alpha(WHITE, 0.65),
            Align::Center,
            false,
        );
        self.screen = crate::app::Screen::Story { t: t + dt };
        true
    }
}
