use super::direction::{ease, Beat};
use super::*;
use crate::app::journey::Masthead;
use crate::comic::PAPER;

const ROLL_CALL: (f32, f32) = (546.0, 236.0);
const LAST_WORDS: f32 = 2.6;

impl App {
    pub(super) fn scene_journey(&mut self, beat: &Beat, t: f32) {
        if !self.journey_told() {
            return;
        }
        match beat.kind {
            1 if beat.page == 0 => self.journey_strip(ROLL_CALL, t - 0.9),
            2 if beat.page + 1 == beat.pages && t > LAST_WORDS => self.scene_cover(t - LAST_WORDS),
            _ => {}
        }
    }

    fn scene_cover(&mut self, t: f32) {
        let still = crate::tweaks::current().reduce_motion;
        let t = if still { 99.0 } else { t };
        self.ui.rect(0.0, 0.0, VW, VH, alpha(PAPER, ease(t / 0.4)));
        let title = tr3("CAMPEÃO", "CHAMPION", "CAMPEÓN");
        let accent = hex("#ff3d4f");
        let masthead = Masthead {
            title,
            stamp: "",
            area: Rect::new(28.0, 70.0, 1224.0, 464.0),
        };
        self.journey_cover(&masthead, accent, t - 0.2);
    }
}
