use super::settled;
use crate::app::journey::Masthead;
use crate::app::App;
use crate::gfx::*;
use crate::story::{rank, text, StoryRun};

impl App {
    pub(crate) fn story_cover_page(&mut self, run: &StoryRun, accent: Color, t: f32) {
        self.story_paper(accent, text::campaign_title(), &text::score_line(run.score));
        let rank = rank::line(rank::of_run(run));
        let masthead = Masthead {
            title: text::story_clear(),
            stamp: &rank,
            area: Rect::new(28.0, 58.0, 1224.0, 588.0),
        };
        self.journey_cover(&masthead, accent, settled(t));
    }
}
