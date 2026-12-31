use crate::app::App;
use crate::comic::{panel::Panel, INK};
use crate::gfx::*;
use crate::story::text;
use crate::ui::*;
use ume_engine::stage_objects::StageObjects;

const HUD_TOP: f32 = 82.0;
const TARGET_BAR: (f32, f32, f32, f32) = (700.0, 34.0, 540.0, 20.0);

impl App {
    pub(crate) fn story_hud(&self) {
        let Some(run) = self.story.as_ref() else {
            return;
        };
        let objects = self.session.as_ref().map(|s| &s.m.objects);
        let line = match objects.filter(|_| run.bonus) {
            Some(o) => format!(
                "{} · {} {}",
                text::bonus_hud(o.intact_count(), o.breakables.len()),
                run.score + self.story_fight_score(),
                crate::i18n::tr("PONTOS", "POINTS")
            ),
            None => text::hud(
                run.stage,
                run.wave,
                run.stage_def().waves.len(),
                run.is_boss_fight(),
                run.score,
            ),
        };
        Panel::strip(&self.ui, (VW / 2.0, HUD_TOP), (150.0, 36.0), hex("#ffcc33"));
        self.ui.text(
            &line,
            VW / 2.0,
            HUD_TOP + 17.0,
            15.0,
            INK,
            Align::Center,
            true,
        );
        self.ui.text(
            &text::credits_line(run.credits),
            VW / 2.0,
            HUD_TOP + 31.0,
            11.0,
            alpha(INK, 0.72),
            Align::Center,
            false,
        );
        if let Some(o) = objects.filter(|_| run.bonus) {
            self.story_bonus_target_bar(o);
        }
        self.story_go_cue();
        self.story_street_hud();
        self.story_pact_ribbon();
    }

    fn story_go_cue(&self) {
        if !self.session.as_ref().is_some_and(|s| s.m.lanes.gate) {
            return;
        }
        let pulse = 0.55 + 0.45 * (self.ui.t * 7.0).sin().abs();
        let slide = (self.ui.t * 3.0).fract() * 18.0;
        crate::comic::burst::splash(
            &self.ui,
            (VW - 98.0, 320.0),
            (104.0, 52.0),
            Color::new(1.0, 0.62, 0.12, 0.42 * pulse),
        );
        let ink = |a: f32| alpha(INK, a);
        self.ui.text_bold(
            text::go(),
            VW - 120.0,
            330.0,
            32.0,
            Color::new(1.0, 0.86, 0.3, pulse),
            ink(pulse),
            Align::Center,
        );
        for k in 0..3 {
            let fade = pulse * (1.0 - k as f32 * 0.28);
            self.ui.text_bold(
                ">",
                VW - 72.0 + k as f32 * 14.0 + slide,
                334.0,
                34.0,
                Color::new(1.0, 0.86, 0.3, fade),
                ink(fade),
                Align::Center,
            );
        }
    }

    fn story_bonus_target_bar(&self, objects: &StageObjects) {
        let total: f32 = objects.breakables.iter().map(|b| b.life_max).sum();
        let left: f32 = objects.breakables.iter().map(|b| b.life.max(0.0)).sum();
        let ratio = if total > 0.0 {
            (left / total).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (x, y, w, h) = TARGET_BAR;
        let solid = objects.breakables.iter().any(|b| b.solid);
        self.ui
            .adapted_glass(x - 6.0, y - 26.0, w + 12.0, h + 36.0, hex("#ffcc33"), 1.0);
        self.ui.text(
            text::bonus_banner(),
            x,
            y - 7.0,
            15.0,
            hex("#ffe08a"),
            Align::Left,
            true,
        );
        self.ui.text(
            text::bonus_goal(solid),
            x + w,
            y - 7.0,
            15.0,
            WHITE,
            Align::Right,
            true,
        );
        self.ui.rect(
            x - 2.0,
            y - 2.0,
            w + 4.0,
            h + 4.0,
            Color::new(0.0, 0.0, 0.0, 0.9),
        );
        self.ui.rect(x, y, w, h, Color::new(0.2, 0.12, 0.04, 1.0));
        let fill = if ratio < 0.3 {
            hex("#ff5a3d")
        } else {
            hex("#ffb02e")
        };
        self.ui.rect(x, y, w * ratio, h, fill);
        self.ui
            .rect(x, y, w * ratio, h * 0.4, Color::new(1.0, 1.0, 1.0, 0.3));
    }
}
