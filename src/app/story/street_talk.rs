use crate::app::App;
use crate::gfx::*;
use crate::story::events::life::Say;
use crate::toolkit::comic::balloon::Balloon;
use crate::toolkit::comic::lettering::{sfx, Sfx};
use crate::ui::*;

const TICK: f32 = 1.0 / 60.0;
const MARGIN: f32 = 150.0;
const WIDE: f32 = 230.0;
const SIZE: f32 = 19.0;
const RISE: f32 = 58.0;
const TOP: f32 = 214.0;
const UNDER_THE_NEWS: f32 = 292.0;
const LETTERS: f32 = 42.0;

impl App {
    pub(super) fn story_street_talk(&self, lines: &[Say]) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        for line in lines {
            let mouth = self
                .ui
                .to_virtual(self.g.shown(&session.m, line.x, line.lane - line.tall));
            let t = line.age as f32 * TICK;
            if line.loud {
                let wide = line.text.chars().count() as f32 * LETTERS * 0.62;
                let x = (mouth.x - wide * 0.5).clamp(24.0, VW - wide - 24.0);
                let fill = Color::new(1.0, 0.86, 0.24, line.fade());
                let sound = Sfx {
                    text: line.text,
                    x,
                    y: (mouth.y - t * 26.0).max(UNDER_THE_NEWS),
                    size: LETTERS,
                    slope: -0.09,
                    fill,
                    edge: Color::new(0.1, 0.04, 0.12, line.fade()),
                };
                sfx(&self.ui, &sound, t);
                continue;
            }
            if mouth.x < 0.0 || mouth.x > VW {
                continue;
            }
            Balloon {
                text: line.text,
                x: mouth.x.clamp(MARGIN, VW - MARGIN),
                y: (mouth.y - RISE).max(TOP),
                wide: WIDE,
                size: SIZE,
                tail: (mouth.x, mouth.y.max(TOP + 44.0)),
                accent: hex("#d8362a"),
            }
            .draw(&self.ui, t);
        }
    }
}
