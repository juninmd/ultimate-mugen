use super::pages::{deep, settled};
use crate::app::App;
use crate::comic::balloon::Caption;
use crate::gfx::*;
use crate::poly;
use crate::story::{pact, StoryRun, STAGES};
use crate::ui::*;

const RIBBON: (f32, f32, f32, f32) = (16.0, 102.0, 92.0, 28.0);
const SIGIL_X: f32 = 31.0;
const SIGIL_GAP: f32 = 26.0;
const SIGIL_Y: f32 = 116.0;

impl App {
    pub(crate) fn story_pact_witness(&mut self, run: &StoryRun, accent: Color, t: f32) {
        let t = settled(t);
        if let Some((who, line)) = pact::witness_line(run) {
            let text = format!("{who}: {line}");
            Caption {
                text: &text,
                x: 872.0,
                y: 660.0,
                wide: 382.0,
                size: 13.0,
            }
            .draw(&self.ui, t - 0.35);
            return;
        }
        if run.stage + 1 == STAGES.len() && run.pacts.choices.len() >= pact::PACT_STAGES {
            let title = pact::ending_title(&run.pacts).to_uppercase();
            self.ui.text(
                &title,
                VW - 26.0,
                674.0,
                17.0,
                deep(accent, 0.68),
                Align::Right,
                true,
            );
        }
    }

    pub(crate) fn story_pact_ribbon(&self) {
        let Some(run) = self.story.as_ref() else {
            return;
        };
        if self.mode != crate::app::Mode::Story {
            return;
        }
        let (x, y, w, h) = RIBBON;
        self.ui.rect(x, y, w, h, Color::new(0.04, 0.03, 0.1, 0.72));
        self.ui.rect(x, y + h - 2.0, w, 2.0, hex("#ffcc33"));
        for stage in 0..pact::PACT_STAGES {
            let side = run.pacts.choice(stage);
            self.pact_glyph(SIGIL_X + stage as f32 * SIGIL_GAP, SIGIL_Y, 7.5, side);
        }
    }

    fn pact_glyph(&self, cx: f32, cy: f32, r: f32, side: Option<u8>) {
        let points = match side {
            Some(1) => vec![(cx, cy - r), (cx + r, cy + r), (cx - r, cy + r)],
            _ => vec![(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)],
        };
        let shape: Vec<Vec2> = points
            .into_iter()
            .map(|(px, py)| vec2(self.ui.x(px), self.ui.y(py)))
            .collect();
        match side {
            Some(0) => poly::solid(&shape, hex("#ffcc33")),
            Some(_) => poly::solid(&shape, hex("#b07cff")),
            None => poly::outline(&shape, 1.5 * self.ui.s, hex("#5a5470")),
        }
    }
}
