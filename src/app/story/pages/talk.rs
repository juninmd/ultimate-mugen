use super::{calm, deep, settled};
use crate::app::comic_cast::{Figure, Look};
use crate::app::App;
use crate::comic::balloon::Balloon;
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::story::prefight::{self, Speaker};
use crate::story::{text, StoryRun};
use crate::ui::*;

const TAUNT: i32 = 195;
const GUARD: i32 = 0;
const NIGHT: Color = Color::new(0.62, 0.58, 0.86, 1.0);

struct Frame {
    panel: Panel,
    from: (f32, f32),
    figure: (f32, f32, f32),
    balloon: (f32, f32),
    tail: (f32, f32),
    look_at: Focus,
}

const FRAMES: [Frame; prefight::PAGES] = [
    Frame {
        panel: Panel::new([(28.0, 58.0), (742.0, 58.0), (650.0, 346.0), (28.0, 346.0)]),
        from: (-760.0, 0.0),
        figure: (190.0, 520.0, 440.0),
        balloon: (482.0, 150.0),
        tail: (290.0, 176.0),
        look_at: Focus::on(360.0, 420.0, 1.6),
    },
    Frame {
        panel: Panel::new([
            (762.0, 58.0),
            (1252.0, 58.0),
            (1252.0, 346.0),
            (670.0, 346.0),
        ]),
        from: (620.0, 0.0),
        figure: (1130.0, 510.0, 420.0),
        balloon: (890.0, 156.0),
        tail: (1052.0, 214.0),
        look_at: Focus::on(980.0, 420.0, 1.8),
    },
    Frame {
        panel: Panel::new([(28.0, 364.0), (644.0, 364.0), (552.0, 648.0), (28.0, 648.0)]),
        from: (-700.0, 40.0),
        figure: (140.0, 940.0, 620.0),
        balloon: (440.0, 466.0),
        tail: (254.0, 470.0),
        look_at: Focus::on(300.0, 300.0, 2.2),
    },
    Frame {
        panel: Panel::new([
            (664.0, 364.0),
            (1252.0, 364.0),
            (1252.0, 648.0),
            (572.0, 648.0),
        ]),
        from: (740.0, 40.0),
        figure: (1098.0, 930.0, 620.0),
        balloon: (800.0, 470.0),
        tail: (996.0, 472.0),
        look_at: Focus::on(1000.0, 300.0, 2.2),
    },
];

impl App {
    pub(crate) fn story_talk_page(&mut self, run: &StoryRun, accent: Color, t: f32) {
        self.story_paper(
            accent,
            text::stage_title(run.stage),
            &format!("{}/{}", run.prefight + 1, prefight::PAGES),
        );
        let hero = self.sel.0;
        let hero_id = self.player_char_id();
        let boss = self.story_char(run.stage_boss_id(&hero_id));
        let names = [Some(hero), boss]
            .map(|who| who.map_or(String::new(), |who| self.reg.chars[who].name.clone()));
        for (page, frame) in FRAMES.iter().enumerate().take(run.prefight + 1) {
            let since = settled(if page == run.prefight { t } else { 99.0 });
            let (speaker, line) = prefight::line_for(run, &hero_id, page);
            let who = if speaker == Speaker::Boss {
                boss
            } else {
                Some(hero)
            };
            self.story_talk_panel(
                run,
                frame,
                (who, speaker == Speaker::Hero),
                page >= 2,
                since,
            );
            let line = prefight::fill(&line, &names[0], &names[1]);
            let tint = who.map_or(accent, |who| rgb(self.reg.chars[who].color));
            let (x, y) = frame.balloon;
            Balloon {
                text: &line,
                x,
                y,
                wide: 250.0,
                size: 21.0,
                tail: frame.tail,
                accent: deep(tint, 0.7),
            }
            .draw(&self.ui, since - 0.2);
        }
    }

    fn story_talk_panel(
        &mut self,
        run: &StoryRun,
        frame: &Frame,
        (who, hero): (Option<usize>, bool),
        tense: bool,
        t: f32,
    ) {
        let color = who.map_or(NIGHT, |who| rgb(self.reg.chars[who].color));
        let shown = frame.panel.arriving(t, frame.from);
        self.story_panel(&shown, (color, deep(color, 0.2)), |_| ());
        if !tense {
            self.comic_place(&shown, run.stage_arena(), frame.look_at, NIGHT);
        }
        let clock = self.preview_t;
        self.story_panel_ink(&shown, |app| {
            let area = shown.bounds();
            let (x, bottom, tall) = frame.figure;
            if tense {
                let step = if calm() {
                    0.0
                } else {
                    (app.ui.t * 8.0).floor() % 3.0
                };
                tone::focus_lines(
                    &app.ui,
                    (x, area.y + area.h * 0.45),
                    150.0,
                    54,
                    step,
                    alpha(INK, 0.6),
                );
            }
            tone::halftone(&app.ui, area, tone::Dense::Bottom, alpha(INK, 0.5));
            if let Some(who) = who {
                let pose = if hero { GUARD } else { TAUNT };
                app.comic_figure(
                    &Figure {
                        who,
                        pose,
                        x,
                        bottom,
                        tall,
                        mirror: hero,
                        look: Look::Inked(WHITE),
                    },
                    clock,
                );
            }
        });
    }
}
