use super::{calm, deep, settled};
use crate::app::comic_cast::{Figure, Look};
use crate::app::App;
use crate::comic::balloon::Caption;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::story::{choice, text, StoryRun};
use crate::ui::*;

const SPARE: Panel = Panel::new([(28.0, 120.0), (704.0, 120.0), (560.0, 612.0), (28.0, 612.0)]);
const FINISH: Panel = Panel::new([
    (724.0, 120.0),
    (1252.0, 120.0),
    (1252.0, 612.0),
    (580.0, 612.0),
]);
const DAWN: Color = Color::new(0.56, 0.89, 0.66, 1.0);
const WRATH: Color = Color::new(0.93, 0.2, 0.15, 1.0);
const WARM: Color = Color::new(0.86, 1.0, 0.88, 1.0);
const FALLEN: i32 = 5150;
const STRIKE: i32 = 1000;

impl App {
    pub(crate) fn story_mercy_page(
        &mut self,
        run: &StoryRun,
        accent: Color,
        t: f32,
    ) -> Option<bool> {
        self.story_paper(accent, text::stage_title(run.stage), "?");
        let boss = self.story_char(run.stage_boss_id(&self.player_char_id()));
        let (hero, clock) = (self.sel.0, self.preview_t);
        let aimed = [&SPARE, &FINISH].map(|panel| {
            let area = panel.bounds();
            self.hover_rect(area.x + 70.0, area.y, area.w - 140.0, area.h)
        });
        let lift = |on: bool| if on { 1.015 } else { 1.0 };
        let t = settled(t);
        let spare = SPARE
            .arriving(t, (-760.0, 0.0))
            .moved(0.0, 0.0, lift(aimed[0]));
        self.story_panel(&spare, (DAWN, deep(DAWN, 0.4)), |_| ());
        self.comic_place(
            &spare,
            run.stage_arena(),
            Focus::on(420.0, 420.0, 1.3),
            WARM,
        );
        self.story_panel_ink(&spare, |app| {
            tone::sunburst(
                &app.ui,
                (300.0, 140.0),
                14,
                if calm() { 0.0 } else { app.ui.t * 0.04 },
                alpha(DAWN, 0.2),
            );
            tone::halftone(
                &app.ui,
                Rect::new(-40.0, 380.0, 800.0, 260.0),
                tone::Dense::Bottom,
                alpha(INK, 0.6),
            );
            if let Some(who) = boss {
                app.comic_figure(
                    &Figure {
                        who,
                        pose: FALLEN,
                        x: 430.0,
                        bottom: 560.0,
                        tall: 250.0,
                        mirror: true,
                        look: Look::Inked(WHITE),
                    },
                    clock,
                );
            }
            app.comic_figure(
                &Figure {
                    who: hero,
                    pose: 0,
                    x: 190.0,
                    bottom: 584.0,
                    tall: 330.0,
                    mirror: false,
                    look: Look::Inked(WHITE),
                },
                clock,
            );
        });
        let finish = FINISH
            .arriving(t - 0.12, (760.0, 0.0))
            .moved(0.0, 0.0, lift(aimed[1]));
        self.story_panel(&finish, (WRATH, deep(WRATH, 0.2)), |app| {
            let step = if calm() {
                0.0
            } else {
                (app.ui.t * 10.0).floor() % 3.0
            };
            tone::focus_lines(&app.ui, (960.0, 360.0), 170.0, 60, step, alpha(INK, 0.7));
            tone::halftone(
                &app.ui,
                Rect::new(540.0, 380.0, 780.0, 260.0),
                tone::Dense::Bottom,
                alpha(INK, 0.6),
            );
            if let Some(who) = boss {
                app.comic_figure(
                    &Figure {
                        who,
                        pose: FALLEN,
                        x: 1130.0,
                        bottom: 566.0,
                        tall: 260.0,
                        mirror: true,
                        look: Look::Shadow(WRATH),
                    },
                    clock,
                );
            }
            app.comic_figure(
                &Figure {
                    who: hero,
                    pose: STRIKE,
                    x: 880.0,
                    bottom: 640.0,
                    tall: 420.0,
                    mirror: false,
                    look: Look::Shadow(WHITE),
                },
                clock,
            );
        });
        for (word, x, fill) in [
            (choice::spare_label(), 60.0, DAWN),
            (choice::finish_label(), 850.0, WRATH),
        ] {
            let size = self.fit_size(word, 64.0, 34.0, 330.0);
            sfx(
                &self.ui,
                &Sfx {
                    text: word,
                    x,
                    y: 582.0,
                    size,
                    slope: -0.05,
                    fill: poly_light(fill),
                    edge: INK,
                },
                t - 0.3,
            );
        }
        Caption {
            text: choice::prompt(),
            x: 390.0,
            y: 66.0,
            wide: 620.0,
            size: 23.0,
        }
        .draw(&self.ui, t);
        self.ui.text(
            choice::hint(),
            VW / 2.0,
            692.0,
            19.0,
            INK,
            Align::Center,
            true,
        );
        [(&SPARE, true), (&FINISH, false)]
            .into_iter()
            .find(|(panel, _)| self.tapped_panel(panel))
            .map(|(_, mercy)| mercy)
    }

    fn tapped_panel(&self, panel: &Panel) -> bool {
        let area = panel.bounds();
        let (x, w) = if area.x < 100.0 {
            (area.x, 600.0)
        } else {
            (652.0, VW - 652.0)
        };
        self.tapped_in(x, area.y, w, area.h)
    }
}

fn poly_light(color: Color) -> Color {
    crate::poly::lerp_c(color, WHITE, 0.35)
}
