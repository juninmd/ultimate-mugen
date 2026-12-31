use super::*;
use crate::app::comic_cast::{Figure, Look};
use crate::comic::balloon::{Balloon, Caption};
use crate::comic::burst::star;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK, PAPER};
use crate::nemesis::{lines, names};
use crate::poly::lerp_c;

mod ambush;
mod revenge;

pub(super) const READ: f32 = 1.8;
const BLOOD: Color = Color::new(0.86, 0.1, 0.13, 1.0);
const NIGHT: Color = Color::new(0.2, 0.05, 0.1, 1.0);
const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);
const DUSK: Color = Color::new(0.62, 0.4, 0.5, 1.0);
const WIN: i32 = 181;
const FALLEN: i32 = 5150;
const STRIKE: i32 = 1000;

const PORTRAIT: Panel = Panel::new([(28.0, 58.0), (770.0, 58.0), (690.0, 646.0), (28.0, 646.0)]);
const DEFEAT: Panel = Panel::new([
    (790.0, 58.0),
    (1252.0, 58.0),
    (1252.0, 318.0),
    (755.0, 318.0),
]);
const LESSON: Panel = Panel::new([
    (752.0, 336.0),
    (1252.0, 336.0),
    (1252.0, 646.0),
    (710.0, 646.0),
]);

fn calm() -> bool {
    crate::tweaks::current().reduce_motion
}

fn turning(ui: &Ui) -> f32 {
    if calm() {
        0.0
    } else {
        ui.t * 0.06
    }
}

fn prompt() -> &'static str {
    crate::i18n::tr3("OK para continuar", "OK to continue", "OK para continuar")
}

struct Scene {
    nemesis: Nemesis,
    who: usize,
    hero: usize,
    clock: f32,
    place: String,
}

impl App {
    fn nemesis_scene(&self) -> Option<Scene> {
        let told = self.nemesis.told.as_ref()?;
        let place = self
            .reg
            .stages
            .get(self.sel.2)
            .map_or(String::new(), |stage| {
                stage.id.trim_start_matches("native:").to_string()
            });
        Some(Scene {
            nemesis: told.nemesis.clone(),
            who: told.who,
            hero: self.sel.0,
            clock: self.preview_t,
            place,
        })
    }

    fn nemesis_still(&self, shown: &Panel, accent: Color) -> bool {
        let Some(still) = self
            .nemesis
            .told
            .as_ref()
            .and_then(|told| told.still.as_ref())
        else {
            return false;
        };
        shown.drop_shadow(&self.ui);
        shown.fill(&self.ui, accent, lerp_c(INK, accent, 0.3));
        set_clip(Some(&shown.screen(&self.ui)));
        still.scene(&self.ui, shown.bounds(), accent, 2.5);
        set_clip(None);
        shown.border(&self.ui, 5.0, INK);
        true
    }

    fn nemesis_title(
        &self,
        text: &str,
        (x, y, wide): (f32, f32, f32),
        size: f32,
        fill: Color,
        t: f32,
    ) {
        let size = self.fit_size(text, size, 24.0, wide);
        sfx(
            &self.ui,
            &Sfx {
                text,
                x,
                y,
                size,
                slope: -0.05,
                fill,
                edge: INK,
            },
            t,
        );
    }

    fn nemesis_name(&self, scene: &Scene, (x, y, wide): (f32, f32, f32), t: f32) {
        if t <= 0.0 {
            return;
        }
        let name = scene.nemesis.name.to_uppercase();
        let size = self.fit_size(&name, 58.0, 26.0, wide);
        self.ui
            .text_bold(&name, x, y, size, WHITE, INK, Align::Left);
        let epithet = format!("\u{201c}{}\u{201d}", names::shown(&scene.nemesis.epithet));
        let size = self.fit_size(&epithet, 40.0, 20.0, wide);
        self.ui
            .text_bold(&epithet, x, y + size * 1.02, size, GOLD, INK, Align::Left);
    }

    fn nemesis_level_star(&self, nemesis: &Nemesis, at: (f32, f32), t: f32) {
        if t <= 0.0 {
            return;
        }
        let k = 2.0 - crate::comic::spring_in(t / 0.3);
        star(&self.ui, at, 72.0 * k, BLOOD);
        let line = lines::level(nemesis);
        let (word, number) = line.split_once(' ').unwrap_or((&line, ""));
        self.ui
            .text_bold(word, at.0, at.1 - 12.0, 18.0 * k, WHITE, INK, Align::Center);
        self.ui.text_bold(
            number,
            at.0,
            at.1 + 30.0,
            46.0 * k,
            WHITE,
            INK,
            Align::Center,
        );
    }

    pub(super) fn nemesis_rise_page(&mut self, t: f32) {
        let Some(scene) = self.nemesis_scene() else {
            return;
        };
        let rise = self
            .nemesis
            .told
            .as_ref()
            .map_or(Rise::Born, |told| told.rise);
        self.story_paper(BLOOD, lines::heading(rise), &lines::level(&scene.nemesis));
        let shown = PORTRAIT.arriving(t, (-820.0, 0.0));
        let turn = turning(&self.ui);
        self.story_panel(&shown, (BLOOD, NIGHT), |app| {
            tone::sunburst(&app.ui, (350.0, 268.0), 20, turn, alpha(INK, 0.3));
            tone::halftone(
                &app.ui,
                Rect::new(28.0, 330.0, 742.0, 316.0),
                tone::Dense::Bottom,
                alpha(INK, 0.6),
            );
            app.nemesis_portrait(scene.who, (340.0, 292.0), 84.0, &scene.nemesis);
        });
        self.nemesis_name(&scene, (52.0, 560.0, 560.0), t - 0.45);
        self.nemesis_level_star(&scene.nemesis, (110.0, 146.0), t - 0.7);
        if !self.nemesis_still(&DEFEAT.arriving(t - 0.25, (560.0, 0.0)), DUSK) {
            self.nemesis_fallen_hero(&scene, t - 0.25);
        }
        Caption {
            text: &lines::fall(&scene.nemesis),
            x: 806.0,
            y: 254.0,
            wide: 390.0,
            size: 20.0,
        }
        .draw(&self.ui, t - 0.5);
        self.nemesis_lesson(&scene, t - 0.6);
        let boast = lines::boast(&scene.nemesis, rise);
        Balloon {
            text: &boast,
            x: 594.0,
            y: 148.0,
            wide: 220.0,
            size: 21.0,
            tail: (462.0, 262.0),
            accent: BLOOD,
        }
        .draw(&self.ui, t - 0.9);
        self.story_page_prompt(prompt(), BLOOD);
    }

    fn nemesis_fallen_hero(&mut self, scene: &Scene, t: f32) {
        if t <= 0.0 {
            return;
        }
        let shown = DEFEAT.arriving(t, (560.0, 0.0));
        self.story_panel(&shown, (DUSK, NIGHT), |app| {
            tone::halftone(
                &app.ui,
                DEFEAT.bounds(),
                tone::Dense::Bottom,
                alpha(INK, 0.5),
            );
            app.comic_figure(
                &Figure {
                    who: scene.hero,
                    pose: FALLEN,
                    x: 1010.0,
                    bottom: 306.0,
                    tall: 230.0,
                    mirror: false,
                    look: Look::Inked(WHITE),
                },
                scene.clock,
            );
        });
    }

    fn nemesis_lesson(&mut self, scene: &Scene, t: f32) {
        if t <= 0.0 {
            return;
        }
        let shown = LESSON.arriving(t, (620.0, 60.0));
        let turn = if calm() {
            0.0
        } else {
            (self.ui.t * 9.0).floor() % 3.0
        };
        self.story_panel(&shown, (lerp_c(NIGHT, BLOOD, 0.35), INK), |app| {
            tone::focus_lines(&app.ui, (1120.0, 470.0), 110.0, 46, turn, alpha(BLOOD, 0.5));
            let figure = Figure {
                who: scene.who,
                pose: STRIKE,
                x: 1110.0,
                bottom: 690.0,
                tall: 330.0,
                mirror: true,
                look: Look::Shadow(BLOOD),
            };
            app.comic_figure(&figure, 0.35);
        });
        let (name, how) = if scene.nemesis.learned_now() {
            lines::technique(scene.nemesis.newest_technique())
        } else {
            lines::harder()
        };
        let tag = if scene.nemesis.learned_now() {
            lines::learned()
        } else {
            lines::title()
        };
        self.ui
            .text_bold(tag, 772.0, 380.0, 22.0, GOLD, INK, Align::Left);
        self.nemesis_title(name, (768.0, 432.0, 330.0), 44.0, WHITE, t - 0.2);
        Caption {
            text: how,
            x: 762.0,
            y: 462.0,
            wide: 262.0,
            size: 20.0,
        }
        .draw(&self.ui, t - 0.4);
        Caption {
            text: lines::promise(),
            x: 742.0,
            y: 592.0,
            wide: 420.0,
            size: 18.0,
        }
        .draw(&self.ui, t - 0.7);
    }
}

#[cfg(test)]
mod tests {
    use super::ambush::{ANSWER, ARRIVAL, MEMORY};
    use super::revenge::{BLOW, GROUND, PRIDE};
    use super::*;

    #[test]
    fn no_panel_of_a_page_covers_another_or_leaves_the_paper() {
        for page in [
            [PORTRAIT, DEFEAT, LESSON],
            [ARRIVAL, ANSWER, MEMORY],
            [BLOW, PRIDE, GROUND],
        ] {
            for panel in &page {
                assert!(panel
                    .corners
                    .iter()
                    .all(|(x, y)| (20.0..=1260.0).contains(x) && (56.0..=660.0).contains(y)));
            }
            let [wide, upper, lower] = page.map(|panel| panel.middle());
            assert!(wide != upper && upper != lower);
            assert!(
                page[1].corners[2].1 < page[2].corners[0].1
                    || page[1].corners[1].0 < page[2].corners[0].0
            );
        }
    }
}
