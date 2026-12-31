use super::*;

pub(super) const ARRIVAL: Panel =
    Panel::new([(28.0, 58.0), (1252.0, 58.0), (1252.0, 420.0), (28.0, 486.0)]);
pub(super) const ANSWER: Panel =
    Panel::new([(28.0, 506.0), (560.0, 477.0), (520.0, 646.0), (28.0, 646.0)]);
pub(super) const MEMORY: Panel = Panel::new([
    (580.0, 476.0),
    (1252.0, 440.0),
    (1252.0, 646.0),
    (540.0, 646.0),
]);

impl App {
    pub(in crate::app::nemesis) fn nemesis_ambush_page(&mut self, t: f32) {
        let Some(scene) = self.nemesis_scene() else {
            return;
        };
        self.story_paper(BLOOD, lines::title(), &lines::level(&scene.nemesis));
        let shown = ARRIVAL.arriving(t, (0.0, -460.0));
        self.story_panel(&shown, (NIGHT, INK), |_| ());
        self.comic_place(
            &shown,
            &scene.place,
            Focus::on(700.0, 420.0, 1.25),
            Color::new(0.75, 0.36, 0.42, 1.0),
        );
        let leap = 1.0 - crate::comic::ease_out((t - 0.35) / 0.4);
        self.story_panel_ink(&shown, |app| {
            tone::focus_lines(&app.ui, (860.0, 250.0), 260.0, 60, 0.0, alpha(INK, 0.6));
            tone::halftone(
                &app.ui,
                Rect::new(28.0, 260.0, 1224.0, 226.0),
                tone::Dense::Bottom,
                alpha(INK, 0.55),
            );
            let figure = Figure {
                who: scene.who,
                pose: 0,
                x: 880.0 + leap * 620.0,
                bottom: 690.0,
                tall: 600.0,
                mirror: true,
                look: Look::Inked(WHITE),
            };
            app.nemesis_figure(&figure, &scene.nemesis, 0.0);
        });
        self.nemesis_title(lines::returns(), (56.0, 160.0, 520.0), 92.0, GOLD, t - 0.55);
        self.nemesis_name(&scene, (60.0, 392.0, 470.0), t - 0.8);
        let (hero, hero_id) = (
            crate::registry::short_name(&self.reg.chars[scene.hero].name).to_string(),
            self.player_char_id(),
        );
        self.nemesis_hero_answers(&scene, &hero, t - 1.0);
        self.nemesis_recalls(&scene, t - 1.1);
        let memory = lines::ambush(&scene.nemesis, &hero, &hero_id);
        Balloon {
            text: &memory,
            x: 566.0,
            y: 262.0,
            wide: 270.0,
            size: 22.0,
            tail: (790.0, 210.0),
            accent: BLOOD,
        }
        .draw(&self.ui, t - 0.9);
        self.story_page_prompt(prompt(), BLOOD);
    }

    fn nemesis_hero_answers(&mut self, scene: &Scene, hero: &str, t: f32) {
        if t <= 0.0 {
            return;
        }
        let own = rgb(self.reg.chars[scene.hero].color);
        let shown = ANSWER.arriving(t, (-600.0, 0.0));
        self.story_panel(
            &shown,
            (lerp_c(INK, own, 0.8), lerp_c(INK, own, 0.25)),
            |app| {
                tone::rush(
                    &app.ui,
                    shown.bounds(),
                    if calm() { 0.0 } else { app.ui.t * 0.3 },
                    1.0,
                    alpha(WHITE, 0.22),
                );
                app.comic_figure(
                    &Figure {
                        who: scene.hero,
                        pose: 0,
                        x: 128.0,
                        bottom: 900.0,
                        tall: 430.0,
                        mirror: false,
                        look: Look::Inked(WHITE),
                    },
                    scene.clock,
                );
            },
        );
        let line = lines::answer(&scene.nemesis, hero);
        Balloon {
            text: &line,
            x: 362.0,
            y: 566.0,
            wide: 200.0,
            size: 19.0,
            tail: (200.0, 552.0),
            accent: lerp_c(INK, own, 0.6),
        }
        .draw(&self.ui, t - 0.35);
    }

    fn nemesis_recalls(&mut self, scene: &Scene, t: f32) {
        if t <= 0.0 {
            return;
        }
        let shown = MEMORY.arriving(t, (720.0, 0.0));
        self.story_panel(&shown, (PAPER, DUSK), |app| {
            tone::halftone(&app.ui, MEMORY.bounds(), tone::Dense::Top, alpha(INK, 0.35));
            app.comic_figure(
                &Figure {
                    who: scene.hero,
                    pose: FALLEN,
                    x: 1120.0,
                    bottom: 636.0,
                    tall: 190.0,
                    mirror: true,
                    look: Look::Shadow(BLOOD),
                },
                9.0,
            );
        });
        Caption {
            text: &lines::fall(&scene.nemesis),
            x: 604.0,
            y: 488.0,
            wide: 380.0,
            size: 18.0,
        }
        .draw(&self.ui, t - 0.3);
        let rule = scene.nemesis.rule();
        for order in 0..rule.known() {
            let (name, _) = lines::technique(rule.technique(order));
            let y = 588.0 + (order / 2) as f32 * 32.0;
            self.ui.text_bold(
                name,
                588.0 + (order % 2) as f32 * 214.0,
                y,
                18.0,
                GOLD,
                INK,
                Align::Left,
            );
        }
    }
}
