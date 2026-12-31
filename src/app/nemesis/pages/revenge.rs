use super::*;

pub(super) const BLOW: Panel =
    Panel::new([(28.0, 58.0), (820.0, 58.0), (740.0, 646.0), (28.0, 646.0)]);
pub(super) const PRIDE: Panel = Panel::new([
    (840.0, 58.0),
    (1252.0, 58.0),
    (1252.0, 350.0),
    (800.0, 350.0),
]);
pub(super) const GROUND: Panel = Panel::new([
    (797.0, 368.0),
    (1252.0, 368.0),
    (1252.0, 646.0),
    (760.0, 646.0),
]);

impl App {
    pub(in crate::app::nemesis) fn nemesis_revenge_page(&mut self, t: f32) {
        let Some(scene) = self.nemesis_scene() else {
            return;
        };
        self.story_paper(GOLD, lines::title(), &scene.nemesis.full_name());
        let shown = BLOW.arriving(t, (-860.0, 0.0));
        if !self.nemesis_still(&shown, GOLD) {
            let turn = turning(&self.ui);
            self.story_panel(&shown, (GOLD, BLOOD), |app| {
                tone::sunburst(&app.ui, (400.0, 340.0), 20, turn, alpha(WHITE, 0.3));
                app.comic_figure(
                    &Figure {
                        who: scene.hero,
                        pose: STRIKE,
                        x: 380.0,
                        bottom: 640.0,
                        tall: 480.0,
                        mirror: false,
                        look: Look::Inked(WHITE),
                    },
                    scene.clock,
                );
            });
        }
        self.nemesis_title(
            lines::revenge(),
            (50.0, 616.0, 640.0),
            128.0,
            GOLD,
            t - 0.35,
        );
        self.nemesis_proud_hero(&scene, t - 0.4);
        self.nemesis_grounded(&scene, t - 0.7);
        Caption {
            text: &lines::closure(&scene.nemesis),
            x: 46.0,
            y: 74.0,
            wide: 420.0,
            size: 21.0,
        }
        .draw(&self.ui, t - 0.6);
        self.story_page_prompt(prompt(), GOLD);
    }

    fn nemesis_proud_hero(&mut self, scene: &Scene, t: f32) {
        if t <= 0.0 {
            return;
        }
        let own = rgb(self.reg.chars[scene.hero].color);
        let turn = turning(&self.ui);
        self.story_panel(
            &PRIDE.arriving(t, (480.0, 0.0)),
            (lerp_c(own, WHITE, 0.2), lerp_c(INK, own, 0.4)),
            |app| {
                tone::sunburst(&app.ui, (1040.0, 220.0), 16, turn, alpha(WHITE, 0.3));
                app.comic_figure(
                    &Figure {
                        who: scene.hero,
                        pose: WIN,
                        x: 1040.0,
                        bottom: 430.0,
                        tall: 350.0,
                        mirror: true,
                        look: Look::Inked(WHITE),
                    },
                    scene.clock,
                );
            },
        );
    }

    fn nemesis_grounded(&mut self, scene: &Scene, t: f32) {
        if t <= 0.0 {
            return;
        }
        let hero = crate::registry::short_name(&self.reg.chars[scene.hero].name).to_string();
        self.story_panel(&GROUND.arriving(t, (520.0, 40.0)), (DUSK, INK), |app| {
            tone::halftone(
                &app.ui,
                GROUND.bounds(),
                tone::Dense::Bottom,
                alpha(INK, 0.6),
            );
            app.comic_figure(
                &Figure {
                    who: scene.who,
                    pose: FALLEN,
                    x: 1020.0,
                    bottom: 632.0,
                    tall: 270.0,
                    mirror: true,
                    look: Look::Inked(WHITE),
                },
                9.0,
            );
        });
        let line = lines::surrender(&scene.nemesis, &hero);
        Balloon {
            text: &line,
            x: 1010.0,
            y: 440.0,
            wide: 250.0,
            size: 20.0,
            tail: (960.0, 556.0),
            accent: BLOOD,
        }
        .draw(&self.ui, t - 0.3);
    }
}
