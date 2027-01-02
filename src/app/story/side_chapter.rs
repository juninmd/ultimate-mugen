use crate::app::App;
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::side_chapter;
use crate::ui::*;

impl App {
    pub(crate) fn story_side_chapter_active(&self) -> bool {
        self.story
            .as_ref()
            .is_some_and(|r| side_chapter::pending(r, &self.player_char_id()).is_some())
    }

    pub(crate) fn story_side_chapter_page(&mut self, t: f32, dt: f32) -> bool {
        let Some(run) = self.story.clone() else {
            return false;
        };
        let Some(scene) = side_chapter::scene(
            &run,
            &self.player_char_id(),
            &crate::registry::short_name(&self.reg.chars[self.sel.0].name),
        ) else {
            return false;
        };
        let [r, g, b] = run.stage_accent();
        let accent = Color::new(r, g, b, 1.0);
        self.ui
            .rect(0.0, 0.0, VW, VH, Color::new(0.03, 0.03, 0.06, 0.97));
        self.ui.rect(0.0, 0.0, VW, 120.0, alpha(accent, 0.12));
        self.ui.text(
            &scene.stamp,
            VW / 2.0,
            54.0,
            18.0,
            hex("#d8c9a8"),
            Align::Center,
            true,
        );
        self.ui.text_bold(
            &scene.title,
            VW / 2.0,
            96.0,
            40.0,
            accent,
            BLACK,
            Align::Center,
        );
        self.ui.text(
            &scene.subtitle,
            VW / 2.0,
            132.0,
            20.0,
            WHITE,
            Align::Center,
            false,
        );

        let panel_y = 170.0;
        self.ui
            .adapted_glass(VW / 2.0 - 470.0, panel_y, 940.0, 360.0, accent, 0.9);
        self.ui.text(
            &format!(
                "{}  ×  {}",
                scene.hero.to_uppercase(),
                scene.guest.to_uppercase()
            ),
            VW / 2.0,
            panel_y + 34.0,
            20.0,
            accent,
            Align::Center,
            true,
        );
        for (i, line) in scene.lines.iter().enumerate() {
            let y = panel_y + 96.0 + i as f32 * 72.0;
            self.ui
                .text(line, VW / 2.0, y, 22.0, WHITE, Align::Center, false);
        }

        let reward = if scene.reward_life > 0.0 && scene.reward_score > 0 {
            format!(
                "+{}% HP   +{} pts",
                (scene.reward_life * 100.0) as i32,
                scene.reward_score
            )
        } else if scene.reward_life > 0.0 {
            format!("+{}% HP", (scene.reward_life * 100.0) as i32)
        } else {
            format!("+{} pts", scene.reward_score)
        };
        self.ui.text(
            &reward,
            VW / 2.0,
            570.0,
            24.0,
            hex("#ffd27a"),
            Align::Center,
            true,
        );
        self.ui.text(
            tr3(
                "Enter/toque para continuar",
                "Enter/tap to continue",
                "Enter/toca para continuar",
            ),
            VW / 2.0,
            690.0,
            16.0,
            alpha(WHITE, 0.65),
            Align::Center,
            false,
        );

        let confirmed = (self.c.pressed(nav::OK | nav::START) && t > 0.35)
            || self.tapped_in(0.0, 0.0, VW, VH)
            || self.c.pressed(nav::BACK);
        if confirmed {
            let hero_id = self.player_char_id();
            let hero_name = crate::registry::short_name(&self.reg.chars[self.sel.0].name).to_string();
            if let Some(run) = self.story.as_mut() {
                if let Some(kind) = side_chapter::pending(run, &hero_id) {
                    let scene = side_chapter::build(kind, run, &hero_id, &hero_name);
                    side_chapter::apply_reward(run, &scene);
                    side_chapter::mark_seen(run, kind);
                }
            }
            self.audio.sfx("confirm");
            self.save_story_progress();
            self.story_resume_cleared();
            return true;
        }
        self.screen = crate::app::Screen::Story { t: t + dt };
        true
    }
}
