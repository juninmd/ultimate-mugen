use super::{calm, deep, settled};
use crate::app::comic_cast::{Figure, Look};
use crate::app::App;
use crate::comic::balloon::Caption;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::{pact, StoryRun};
use crate::ui::*;

const LEFT: Panel = Panel::new([(28.0, 120.0), (704.0, 120.0), (560.0, 612.0), (28.0, 612.0)]);
const RIGHT: Panel = Panel::new([
    (724.0, 120.0),
    (1252.0, 120.0),
    (1252.0, 612.0),
    (580.0, 612.0),
]);
const LANTERN: Color = Color::new(1.0, 0.78, 0.3, 1.0);
const SHADOW: Color = Color::new(0.55, 0.32, 0.92, 1.0);
const WARM: Color = Color::new(0.98, 0.92, 0.82, 1.0);
const STRIKE: i32 = 1000;

impl App {
    pub(crate) fn story_pact_page(&mut self, run: &StoryRun, t: f32) -> Option<u8> {
        let stage = run.stage.saturating_sub(1).min(pact::PACT_STAGES - 1);
        let done = &crate::story::STAGES[stage.min(crate::story::STAGES.len() - 1)];
        let cleared = run.script().stage(run.stage.saturating_sub(1));
        let (arena, tint) =
            cleared.map_or((done.arena, done.accent), |s| (s.arena.as_str(), s.accent));
        let accent = Color::new(tint[0], tint[1], tint[2], 1.0);
        let folio = format!(
            "{} · {}/{}",
            pact::witness(stage),
            stage + 1,
            pact::PACT_STAGES
        );
        let heading = pact::title(stage).to_uppercase();
        self.story_paper(accent, &heading, &folio);
        let hero = self.sel.0;
        let clock = self.preview_t;
        let aimed = [&LEFT, &RIGHT].map(|panel| {
            let area = panel.bounds();
            self.hover_rect(area.x + 70.0, area.y, area.w - 140.0, area.h)
        });
        let lift = |on: bool| if on { 1.015 } else { 1.0 };
        let t = settled(t);
        let left = LEFT
            .arriving(t, (-760.0, 0.0))
            .moved(0.0, 0.0, lift(aimed[0]));
        self.story_panel(&left, (LANTERN, deep(LANTERN, 0.42)), |_| ());
        self.comic_place(&left, arena, Focus::on(400.0, 420.0, 1.3), WARM);
        self.story_panel_ink(&left, |app| {
            tone::sunburst(
                &app.ui,
                (320.0, 140.0),
                14,
                if calm() { 0.0 } else { app.ui.t * 0.04 },
                alpha(LANTERN, 0.25),
            );
            tone::halftone(
                &app.ui,
                Rect::new(-40.0, 380.0, 800.0, 260.0),
                tone::Dense::Bottom,
                alpha(INK, 0.55),
            );
            app.comic_figure(
                &Figure {
                    who: hero,
                    pose: 0,
                    x: 350.0,
                    bottom: 584.0,
                    tall: 360.0,
                    mirror: false,
                    look: Look::Inked(WHITE),
                },
                clock,
            );
        });
        let right = RIGHT
            .arriving(t - 0.12, (760.0, 0.0))
            .moved(0.0, 0.0, lift(aimed[1]));
        self.story_panel(&right, (SHADOW, deep(SHADOW, 0.18)), |app| {
            let step = if calm() {
                0.0
            } else {
                (app.ui.t * 10.0).floor() % 3.0
            };
            tone::focus_lines(&app.ui, (960.0, 340.0), 160.0, 56, step, alpha(INK, 0.65));
            tone::halftone(
                &app.ui,
                Rect::new(540.0, 380.0, 780.0, 260.0),
                tone::Dense::Bottom,
                alpha(INK, 0.6),
            );
            app.comic_figure(
                &Figure {
                    who: hero,
                    pose: STRIKE,
                    x: 940.0,
                    bottom: 642.0,
                    tall: 418.0,
                    mirror: false,
                    look: Look::Shadow(WHITE),
                },
                clock,
            );
        });
        for (side, x, fill) in [(0u8, 56.0, LANTERN), (1u8, 812.0, SHADOW)] {
            let word = pact::label(stage, side);
            let size = self.fit_size(word, 60.0, 26.0, 420.0);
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
            Caption {
                text: pact::blurb(stage, side),
                x: x + 4.0,
                y: 368.0,
                wide: 370.0,
                size: 16.0,
            }
            .draw(&self.ui, t - 0.4);
        }
        Caption {
            text: pact::prompt(stage),
            x: 260.0,
            y: 42.0,
            wide: 760.0,
            size: 17.0,
        }
        .draw(&self.ui, t);
        self.ui.text(
            tr3("PACTO", "PACT", "PACTO"),
            VW / 2.0,
            692.0,
            16.0,
            INK,
            Align::Center,
            true,
        );
        self.ui.text(
            pact::hint(),
            VW / 2.0,
            710.0,
            15.0,
            INK,
            Align::Center,
            false,
        );
        [(&LEFT, 0u8), (&RIGHT, 1u8)]
            .into_iter()
            .find(|(panel, _)| self.tapped_pact(panel))
            .map(|(_, side)| side)
    }

    fn tapped_pact(&self, panel: &Panel) -> bool {
        let inside = |p: Vec2| {
            let v = self.ui.to_virtual(p);
            point_in_panel(&panel.corners, v.x, v.y)
        };
        let dpi = dpi_scale().max(0.01);
        (is_mouse_button_pressed(MouseButton::Left) && inside(mouse_position().into()))
            || touches()
                .iter()
                .any(|t| t.phase == TouchPhase::Started && inside(t.position / dpi))
    }
}

fn point_in_panel(corners: &[(f32, f32); 4], x: f32, y: f32) -> bool {
    let mut side = 0.0_f32;
    for i in 0..4 {
        let (x1, y1) = corners[i];
        let (x2, y2) = corners[(i + 1) % 4];
        let cross = (x2 - x1) * (y - y1) - (y2 - y1) * (x - x1);
        if cross.abs() < 1e-4 {
            continue;
        }
        if side == 0.0 {
            side = cross.signum();
        } else if cross.signum() != side {
            return false;
        }
    }
    true
}

fn poly_light(color: Color) -> Color {
    crate::poly::lerp_c(color, WHITE, 0.35)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tapped_panels_follow_the_slanted_edges() {
        assert!(point_in_panel(&LEFT.corners, 680.0, 150.0));
        assert!(!point_in_panel(&RIGHT.corners, 680.0, 150.0));
        assert!(point_in_panel(&RIGHT.corners, 600.0, 590.0));
        assert!(!point_in_panel(&LEFT.corners, 600.0, 590.0));
        assert!(!point_in_panel(&LEFT.corners, 570.0, 610.0));
        assert!(!point_in_panel(&RIGHT.corners, 570.0, 610.0));
    }
}
