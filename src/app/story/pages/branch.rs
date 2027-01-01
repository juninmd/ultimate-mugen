use super::{calm, deep, settled};
use crate::app::comic_cast::{Figure, Look};
use crate::app::App;
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::{branch, text, StoryRun};
use crate::ui::*;

const LEFT: Panel = Panel::new([(28.0, 96.0), (612.0, 96.0), (560.0, 618.0), (28.0, 618.0)]);
const RIGHT: Panel = Panel::new([
    (668.0, 96.0),
    (1252.0, 96.0),
    (1252.0, 618.0),
    (700.0, 618.0),
]);
const MAIN: Color = Color::new(1.0, 0.78, 0.3, 1.0);
const ALT: Color = Color::new(0.95, 0.35, 0.25, 1.0);
const DUSK: Color = Color::new(0.88, 0.84, 0.92, 1.0);
const WIN: i32 = 181;

impl App {
    pub(crate) fn story_branch_page(
        &mut self,
        run: &StoryRun,
        accent: Color,
        t: f32,
    ) -> Option<u8> {
        let t = settled(t);
        self.story_paper(
            accent,
            branch::title(),
            &format!("{}/{}", run.stage + 1, run.stage_count()),
        );
        let alt_id = run
            .script()
            .stage(run.stage)
            .map(|stage| stage.alt_boss.clone())
            .unwrap_or_default();
        let alt_boss = self.story_char(&alt_id);
        let alt_name = alt_boss
            .map(|index| self.reg.chars[index].name.clone())
            .unwrap_or_default();
        let hero = self.sel.0;
        let clock = self.preview_t;
        let hover_main = self.hover_rect(28.0, 96.0, 584.0, 522.0);
        let hover_alt = self.hover_rect(668.0, 96.0, 584.0, 522.0);

        let left = LEFT.arriving(t, (-720.0, 0.0));
        self.story_panel(
            &left,
            (
                if hover_main {
                    deep(MAIN, 0.32)
                } else {
                    deep(MAIN, 0.2)
                },
                INK,
            ),
            |_| (),
        );
        self.comic_place(
            &left,
            run.stage_arena(),
            Focus::on(360.0, 340.0, 1.24),
            DUSK,
        );
        self.story_panel_ink(&left, |app| {
            tone::halftone(
                &app.ui,
                Rect::new(-40.0, 330.0, 760.0, 300.0),
                tone::Dense::Bottom,
                alpha(INK, 0.8),
            );
            app.comic_figure(
                &Figure {
                    who: hero,
                    pose: WIN,
                    x: 360.0,
                    bottom: 540.0,
                    tall: 360.0,
                    mirror: false,
                    look: Look::Inked(WHITE),
                },
                clock,
            );
        });

        let right = RIGHT.arriving(t - 0.12, (720.0, 0.0));
        self.story_panel(
            &right,
            (
                if hover_alt {
                    deep(ALT, 0.32)
                } else {
                    deep(ALT, 0.2)
                },
                INK,
            ),
            |app| {
                let step = if calm() {
                    0.0
                } else {
                    (app.ui.t * 10.0).floor() % 3.0
                };
                tone::focus_lines(&app.ui, (980.0, 290.0), 170.0, 48, step, alpha(INK, 0.55));
                tone::halftone(
                    &app.ui,
                    Rect::new(660.0, 330.0, 620.0, 300.0),
                    tone::Dense::Bottom,
                    alpha(INK, 0.82),
                );
                if let Some(who) = alt_boss {
                    app.comic_figure(
                        &Figure {
                            who,
                            pose: 0,
                            x: 985.0,
                            bottom: 512.0,
                            tall: 330.0,
                            mirror: true,
                            look: Look::Shadow(alpha(WHITE, 0.85)),
                        },
                        clock,
                    );
                }
            },
        );

        for (x, road, color) in [
            (54.0, branch::Road::Main, MAIN),
            (694.0, branch::Road::Alternate, ALT),
        ] {
            self.ui.gradient_v(
                x - 26.0,
                448.0,
                584.0,
                170.0,
                alpha(INK, 0.0),
                alpha(INK, 0.72),
            );
            let label = road.label();
            let size = self.fit_size(label, 42.0, 24.0, 470.0);
            self.ui.rect(x - 12.0, 112.0, 70.0, 42.0, alpha(INK, 0.82));
            self.ui.rect_lines(x - 12.0, 112.0, 70.0, 42.0, 2.0, color);
            let cx = x + 23.0;
            let cy = 133.0;
            let arrow = self.ui.pts(if road == branch::Road::Main {
                vec![
                    vec2(cx + 7.0, cy - 9.0),
                    vec2(cx - 8.0, cy),
                    vec2(cx + 7.0, cy + 9.0),
                ]
            } else {
                vec![
                    vec2(cx - 7.0, cy - 9.0),
                    vec2(cx + 8.0, cy),
                    vec2(cx - 7.0, cy + 9.0),
                ]
            });
            crate::poly::solid(&arrow, color);
            self.ui
                .text_bold(label, x, 338.0, size, color, INK, Align::Left);
            self.ui.text(
                &text::stage_label(run.stage),
                x,
                392.0,
                16.0,
                alpha(WHITE, 0.85),
                Align::Left,
                true,
            );
            let title = text::stage_title(run.stage);
            let title_size = self.fit_size(title, 32.0, 20.0, 470.0);
            self.ui
                .text_bold(title, x, 432.0, title_size, WHITE, INK, Align::Left);
            self.ui.text_bold(
                road.blurb(),
                x,
                486.0,
                16.0,
                hex("#f2ece4"),
                INK,
                Align::Left,
            );
            self.ui
                .text_bold(road.reward(), x, 548.0, 16.0, color, INK, Align::Left);
            if road == branch::Road::Alternate && !alt_name.is_empty() {
                let line = tr3("Chefe: {name}", "Boss: {name}", "Jefe: {name}")
                    .replace("{name}", &alt_name);
                self.ui
                    .text(&line, x, 584.0, 15.0, alpha(WHITE, 0.8), Align::Left, false);
            }
        }

        if self.tapped_in(28.0, 96.0, 584.0, 522.0) {
            return Some(branch::Road::Main.key());
        }
        if self.tapped_in(668.0, 96.0, 584.0, 522.0) {
            return Some(branch::Road::Alternate.key());
        }
        None
    }
}
