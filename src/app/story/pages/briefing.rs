use super::{calm, deep, settled};
use crate::app::App;
use crate::comic::balloon::{Balloon, Caption};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::story::{briefing, text, StoryRun};
use crate::ui::*;

const PLACE: Panel = Panel::new([(28.0, 58.0), (1252.0, 58.0), (1218.0, 360.0), (28.0, 360.0)]);
const CHOICE: Panel = Panel::new([
    (28.0, 382.0),
    (1252.0, 382.0),
    (1252.0, 648.0),
    (28.0, 648.0),
]);
const DUSK: Color = Color::new(0.88, 0.84, 0.92, 1.0);

impl App {
    pub(crate) fn story_briefing_page(
        &mut self,
        run: &StoryRun,
        accent: Color,
        t: f32,
    ) -> Option<u8> {
        let heading = text::campaign_title();
        self.story_paper(
            accent,
            heading,
            &format!("{}/{}", run.stage + 1, run.stage_count()),
        );
        let drift = if calm() {
            0.0
        } else {
            (self.ui.t * 0.1).sin() * 40.0
        };
        self.story_panel(&PLACE, (deep(accent, 0.28), INK), |_| ());
        self.comic_place(
            &PLACE,
            run.stage_arena(),
            Focus::on(640.0 + drift, 360.0, 1.18),
            DUSK,
        );
        set_clip(Some(&PLACE.screen(&self.ui)));
        tone::halftone(
            &self.ui,
            Rect::new(28.0, 210.0, 1224.0, 150.0),
            tone::Dense::Bottom,
            alpha(INK, 0.55),
        );
        let title = text::stage_title(run.stage);
        let size = self.fit_size(title, 62.0, 34.0, 760.0);
        self.ui.text_bold(
            &text::stage_label(run.stage),
            58.0,
            270.0,
            24.0,
            accent,
            INK,
            Align::Left,
        );
        self.ui
            .text_bold(title, 58.0, 326.0, size, WHITE, INK, Align::Left);
        set_clip(None);
        PLACE.border(&self.ui, 5.0, INK);

        let line = briefing::line(run.stage, run.briefing.min(1) as usize);
        Caption {
            text: line,
            x: 58.0,
            y: 72.0,
            wide: 760.0,
            size: 20.0,
        }
        .draw(&self.ui, settled(t) - 0.1);

        if run.briefing + 1 < briefing::PAGES {
            let hint = crate::i18n::tr3(
                "Toque para continuar",
                "Tap to continue",
                "Toca para continuar",
            );
            Balloon {
                text: hint,
                x: 980.0,
                y: 286.0,
                wide: 220.0,
                size: 18.0,
                tail: (1030.0, 360.0),
                accent: deep(accent, 0.6),
            }
            .draw(&self.ui, settled(t) - 0.3);
            return None;
        }

        let shown = CHOICE.arriving(settled(t), (0.0, 120.0));
        self.story_panel(&shown, (deep(accent, 0.16), INK), |app| {
            tone::halftone(&app.ui, shown.bounds(), tone::Dense::Top, alpha(INK, 0.22));
        });
        self.ui.text_bold(
            crate::i18n::tr3(
                "ESCOLHA SUA ABORDAGEM",
                "CHOOSE YOUR APPROACH",
                "ELIGE TU ENFOQUE",
            ),
            64.0,
            424.0,
            24.0,
            WHITE,
            INK,
            Align::Left,
        );
        let options = [
            briefing::Approach::Blitz,
            briefing::Approach::Fortify,
            briefing::Approach::Sabotage,
        ];
        let mut picked = None;
        for (i, opt) in options.iter().copied().enumerate() {
            let x = 54.0 + i as f32 * 398.0;
            let y = 452.0;
            let w = 374.0;
            let h = 170.0;
            let hover = self.hover_rect(x, y, w, h);
            let color = match opt {
                briefing::Approach::Blitz => Color::new(0.95, 0.35, 0.25, 1.0),
                briefing::Approach::Fortify => Color::new(0.30, 0.78, 0.95, 1.0),
                briefing::Approach::Sabotage => Color::new(0.86, 0.72, 0.22, 1.0),
            };
            let bg = if hover {
                deep(color, 0.34)
            } else {
                deep(color, 0.18)
            };
            let shape = crate::poly::slanted(
                self.ui.x(x),
                self.ui.y(y),
                w * self.ui.s,
                h * self.ui.s,
                14.0 * self.ui.s,
            );
            crate::poly::solid(&shape, bg);
            crate::poly::outline(&shape, 2.0 * self.ui.s, if hover { WHITE } else { color });
            self.ui.text_bold(
                opt.label(),
                x + 24.0,
                y + 42.0,
                30.0,
                WHITE,
                INK,
                Align::Left,
            );
            self.ui.text(
                opt.hint(),
                x + 24.0,
                y + 84.0,
                17.0,
                hex("#efe9e2"),
                Align::Left,
                false,
            );
            let key = match i {
                0 => "1 / ←",
                1 => "2 / ↑",
                _ => "3 / →",
            };
            self.ui.text(
                key,
                x + 24.0,
                y + 146.0,
                15.0,
                alpha(WHITE, 0.8),
                Align::Left,
                false,
            );
            if self.tapped_in(x, y, w, h) {
                picked = Some(opt.key());
            }
        }
        picked
    }
}
