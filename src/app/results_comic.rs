use super::comic_cast::{Figure, Look};
use super::*;
use crate::comic::balloon::Balloon;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::Panel;
use crate::comic::{tone, INK, PAPER};
use crate::poly::lerp_c;

const WIN: i32 = 181;
const ALONE: Panel = Panel::new([(38.0, 74.0), (446.0, 62.0), (432.0, 668.0), (30.0, 676.0)]);
const HERO: Panel = Panel::new([(38.0, 74.0), (446.0, 62.0), (440.0, 424.0), (34.0, 456.0)]);
const BLOW: Panel = Panel::new([(34.0, 472.0), (440.0, 440.0), (432.0, 668.0), (30.0, 676.0)]);
const TITLE: (f32, f32, f32) = (482.0, 292.0, 534.0);
const LINE: (f32, f32) = (770.0, 130.0);

fn title_size(width_at_46: f32) -> f32 {
    (46.0 * TITLE.2 / width_at_46.max(1.0)).clamp(20.0, 46.0)
}

impl App {
    pub(super) fn results_page(&mut self, winner: usize, w: usize, title: &str, accent: Color) {
        let t = if crate::tweaks::current().reduce_motion {
            99.0
        } else {
            self.screen_t
        };
        self.story_paper(
            accent,
            self.mode.label(),
            &crate::match_stats::clock_text(crate::match_stats::snapshot().ticks),
        );
        let told = self.journey_last(winner).is_some();
        self.results_hero(if told { &HERO } else { &ALONE }, w, accent, t);
        self.results_blow(winner, accent, t - 0.16);
        let size = title_size(self.ui.measure(title, 46.0, true));
        sfx(
            &self.ui,
            &Sfx {
                text: title,
                x: TITLE.0,
                y: TITLE.1,
                size,
                slope: 0.0,
                fill: lerp_c(accent, WHITE, 0.35),
                edge: INK,
            },
            t * 1.6 - 0.3,
        );
        if let Some(line) = self.win_line(w) {
            let tail = (LINE.0 - 316.0, LINE.1 + 52.0);
            Balloon {
                text: &line,
                x: LINE.0,
                y: LINE.1,
                wide: 400.0,
                size: 20.0,
                tail,
                accent: lerp_c(INK, accent, 0.6),
            }
            .draw(&self.ui, t - 0.45);
        }
    }

    fn results_hero(&mut self, place: &Panel, who: usize, accent: Color, t: f32) {
        let shown = place.arriving(t, (-520.0, 0.0));
        let area = shown.bounds();
        let turn = if crate::tweaks::current().reduce_motion {
            0.0
        } else {
            self.ui.t * 0.06
        };
        let clock = self.preview_t;
        self.story_panel(
            &shown,
            (lerp_c(accent, PAPER, 0.25), lerp_c(INK, accent, 0.55)),
            |app| {
                tone::sunburst(
                    &app.ui,
                    (area.x + area.w * 0.5, area.y + area.h * 0.5),
                    18,
                    turn,
                    alpha(WHITE, 0.2),
                );
                tone::halftone(
                    &app.ui,
                    Rect::new(area.x, area.y + area.h * 0.45, area.w, area.h * 0.55),
                    tone::Dense::Bottom,
                    alpha(INK, 0.45),
                );
                let tall = (area.h * 0.92 / app.comic_growth(who, WIN)).min(area.w * 1.1);
                app.comic_figure(
                    &Figure {
                        who,
                        pose: WIN,
                        x: area.x + area.w * 0.5,
                        bottom: area.y + area.h * 0.985,
                        tall,
                        mirror: false,
                        look: Look::Inked(WHITE),
                    },
                    clock,
                );
            },
        );
    }

    fn results_blow(&self, winner: usize, accent: Color, t: f32) {
        let Some(still) = self.journey_last(winner).filter(|_| t > 0.0) else {
            return;
        };
        let shown = BLOW.arriving(t, (-520.0, 0.0));
        shown.drop_shadow(&self.ui);
        shown.fill(&self.ui, accent, lerp_c(INK, accent, 0.3));
        set_clip(Some(&shown.screen(&self.ui)));
        still.scene(&self.ui, shown.bounds(), accent, 2.5);
        set_clip(None);
        shown.border(&self.ui, 5.0, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_shrinks_before_it_reaches_the_rank() {
        assert_eq!(title_size(300.0), 46.0);
        for wide in [600.0, 900.0, 1200.0] {
            assert!(wide * title_size(wide) / 46.0 <= TITLE.2 + 0.1);
        }
    }

    #[test]
    fn the_two_panels_share_the_column_without_touching() {
        for (above, below) in [(3, 0), (2, 1)] {
            assert!(HERO.corners[above].1 + 10.0 < BLOW.corners[below].1);
        }
    }
}
