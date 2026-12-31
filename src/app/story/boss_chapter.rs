use super::super::{App, Screen};

impl App {
    pub(crate) fn story_boss_chapter_done(&mut self) {
        if self.story.is_some() {
            self.story_prepare_fight();
            self.screen = Screen::Vs { t: 0.0, step: 0 };
        } else {
            self.go(Screen::Menu {
                cur: crate::app::menu_return::slot(),
            });
        }
    }

    pub(crate) fn story_maybe_boss_chapter(&mut self) -> bool {
        let Some(run) = self.story.as_mut() else {
            return false;
        };
        if !run.is_boss_fight() {
            return false;
        }
        let bit = 1u8 << run.stage.min(7);
        if run.chapter_seen & bit != 0 {
            return false;
        }
        run.chapter_seen |= bit;
        self.audio.stop_music();
        self.session = None;
        self.screen = Screen::Cutscene {
            kind: crate::app::cutscene::story_chapters::STORY_BOSS_CHAPTER,
            page: 0,
            t: 0.0,
        };
        true
    }
}
