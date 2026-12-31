use super::{calm, deep, settled};
use crate::app::comic_cast::{Figure, Look};
use crate::app::App;
use crate::comic::balloon::{Balloon, Caption};
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{ease_out, tone, INK};
use crate::gfx::*;
use crate::story::{beats, text, StoryRun};
use crate::ui::*;

const PLACE: Panel = Panel::new([(28.0, 58.0), (812.0, 58.0), (730.0, 356.0), (28.0, 356.0)]);
const GANG: Panel = Panel::new([
    (832.0, 58.0),
    (1252.0, 58.0),
    (1252.0, 356.0),
    (750.0, 356.0),
]);
const BOSS: Panel = Panel::new([(28.0, 374.0), (664.0, 374.0), (724.0, 646.0), (28.0, 646.0)]);
const HERO: Panel = Panel::new([
    (684.0, 374.0),
    (1252.0, 374.0),
    (1252.0, 646.0),
    (744.0, 646.0),
]);
const MENACE: Color = Color::new(0.86, 0.13, 0.12, 1.0);
const DUSK: Color = Color::new(0.88, 0.84, 0.92, 1.0);
const WIN: i32 = 181;

impl App {
    pub(crate) fn story_intro_page(&mut self, run: &StoryRun, accent: Color, t: f32) {
        let heading = text::campaign_title();
        self.story_paper(
            accent,
            heading,
            &format!("{}/{}", run.stage + 1, run.stage_count()),
        );
        let since = |beat: usize| settled(t - beat as f32 * beats::BEAT_SECONDS);
        self.story_place_panel(run, accent, since(0));
        self.story_gang_panel(run, since(1));
        self.story_boss_panel(run, accent, since(2));
        self.story_hero_panel(run, accent, since(3));
        self.story_pact_witness(run, accent, since(4));
    }

    fn story_place_panel(&mut self, run: &StoryRun, accent: Color, t: f32) {
        let drift = if calm() {
            0.0
        } else {
            (self.ui.t * 0.12).sin() * 60.0
        };
        let zoom = 1.32 - 0.14 * ease_out(t / 2.4);
        self.story_panel(&PLACE, (deep(accent, 0.3), INK), |_| ());
        self.comic_place(
            &PLACE,
            run.stage_arena(),
            Focus::on(640.0 + drift, 360.0, zoom),
            DUSK,
        );
        set_clip(Some(&PLACE.screen(&self.ui)));
        tone::halftone(
            &self.ui,
            Rect::new(28.0, 200.0, 784.0, 156.0),
            tone::Dense::Bottom,
            alpha(INK, 0.62),
        );
        let title = text::stage_title(run.stage);
        let size = self.fit_size(title, 66.0, 34.0, 560.0);
        self.ui.text_bold(
            &text::stage_label(run.stage),
            58.0,
            262.0,
            26.0,
            accent,
            INK,
            Align::Left,
        );
        sfx(
            &self.ui,
            &Sfx {
                text: title,
                x: 54.0,
                y: 328.0,
                size,
                slope: -0.035,
                fill: WHITE,
                edge: INK,
            },
            t - 0.1,
        );
        set_clip(None);
        PLACE.border(&self.ui, 5.0, INK);
        Caption {
            text: beats::stage_beat(run.stage, 0),
            x: 44.0,
            y: 72.0,
            wide: 420.0,
            size: 18.0,
        }
        .draw(&self.ui, t - 0.25);
    }

    fn story_gang_panel(&mut self, run: &StoryRun, t: f32) {
        if t <= 0.0 {
            return;
        }
        let gang = self.story_foes(run);
        let shown = GANG.arriving(t, (520.0, -40.0));
        let clock = self.preview_t;
        self.story_panel(&shown, (MENACE, deep(MENACE, 0.35)), |app| {
            let step = if calm() {
                0.0
            } else {
                (app.ui.t * 9.0).floor()
            };
            tone::focus_lines(
                &app.ui,
                (1010.0, 250.0),
                190.0,
                46,
                step % 3.0,
                alpha(INK, 0.55),
            );
            let count = gang.len().min(4);
            for (i, &who) in gang.iter().take(4).enumerate().rev() {
                let across = (i as f32 + 0.5) / count as f32;
                let tall = if i % 2 == 0 { 292.0 } else { 256.0 };
                let figure = Figure {
                    who,
                    pose: 0,
                    x: 830.0 + across * 390.0,
                    bottom: 366.0,
                    tall,
                    mirror: true,
                    look: Look::Shadow(alpha(WHITE, 0.85)),
                };
                app.comic_figure(&figure, clock + i as f32 * 0.37);
            }
        });
        Caption {
            text: beats::stage_beat(run.stage, 1),
            x: 812.0,
            y: 276.0,
            wide: 390.0,
            size: 18.0,
        }
        .draw(&self.ui, t - 0.25);
    }

    fn story_boss_panel(&mut self, run: &StoryRun, accent: Color, t: f32) {
        if t <= 0.0 {
            return;
        }
        let boss = self.story_char(crate::app::story::boss_profile::stage_boss(
            run,
            &self.player_char_id(),
        ));
        let shown = BOSS.arriving(t, (-700.0, 60.0));
        let clock = self.preview_t;
        self.story_panel(&shown, (accent, deep(accent, 0.25)), |app| {
            tone::sunburst(
                &app.ui,
                (520.0, 560.0),
                16,
                if calm() { 0.0 } else { app.ui.t * 0.05 },
                alpha(INK, 0.22),
            );
            tone::halftone(&app.ui, shown.bounds(), tone::Dense::Top, alpha(INK, 0.4));
            if let Some(who) = boss {
                let figure = Figure {
                    who,
                    pose: 0,
                    x: 540.0,
                    bottom: 860.0,
                    tall: 480.0,
                    mirror: true,
                    look: Look::Inked(WHITE),
                };
                app.comic_figure(&figure, clock);
            }
        });
        if let Some(who) = boss {
            self.draw_story_boss_profile(who, ease_out((t - 0.2) / 0.3));
        }
        Caption {
            text: beats::stage_beat(run.stage, 2),
            x: 44.0,
            y: 388.0,
            wide: 330.0,
            size: 18.0,
        }
        .draw(&self.ui, t - 0.25);
    }

    fn story_hero_panel(&mut self, run: &StoryRun, accent: Color, t: f32) {
        if t <= 0.0 {
            return;
        }
        let who = self.sel.0;
        let own = rgb(self.reg.chars[who].color);
        let shown = HERO.arriving(t, (700.0, 60.0));
        let clock = self.preview_t;
        self.story_panel(&shown, (deep(own, 0.75), deep(own, 0.2)), |app| {
            tone::rush(
                &app.ui,
                shown.bounds(),
                if calm() { 0.0 } else { app.ui.t * 0.3 },
                -1.0,
                alpha(WHITE, 0.22),
            );
            tone::halftone(
                &app.ui,
                shown.bounds(),
                tone::Dense::Bottom,
                alpha(INK, 0.4),
            );
            let figure = Figure {
                who,
                pose: WIN,
                x: 1090.0,
                bottom: 790.0,
                tall: 410.0,
                mirror: true,
                look: Look::Inked(WHITE),
            };
            app.comic_figure(&figure, clock);
        });
        let line = beats::stage_beat(run.stage, 3);
        Balloon {
            text: line,
            x: 858.0,
            y: 466.0,
            wide: 200.0,
            size: 20.0,
            tail: (790.0, 640.0),
            accent: deep(accent, 0.6),
        }
        .draw(&self.ui, t - 0.25);
    }
}
