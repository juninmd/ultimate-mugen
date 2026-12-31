//! Ambience per screen: the menus share one score theme, story cutscenes get another, and music stops elsewhere.
use super::screen::Screen;
use super::App;
use std::cell::Cell;

const MENU_THEME: u32 = 0;
const CUTSCENE_THEME: u32 = 3;
const VERSUS_THEME: u32 = 4;
const RESULTS_THEME: u32 = 2;
const KEEP: u32 = u32::MAX;

thread_local! {
    static CURRENT_THEME: Cell<Option<u32>> = const { Cell::new(None) };
}

fn theme_for(screen: &Screen) -> Option<u32> {
    match screen {
        Screen::Title
        | Screen::Menu { .. }
        | Screen::StoryCheckpoint { .. }
        | Screen::Select { .. }
        | Screen::Controls
        | Screen::CharTuning { .. }
        | Screen::StoryStudio { .. }
        | Screen::EpilogueStudio { .. }
        | Screen::Mugen { .. }
        | Screen::Market
        | Screen::Online { .. }
        | Screen::Tower { .. }
        | Screen::Tournament { .. }
        | Screen::Replays { .. }
        | Screen::Story { .. }
        | Screen::ArenaSetup { .. }
        | Screen::PlayerCard { .. } => Some(MENU_THEME),
        Screen::Stages { .. } => Some(super::music_pick::picked().unwrap_or(MENU_THEME)),
        Screen::Vs { .. } => Some(VERSUS_THEME),
        Screen::Results { .. } | Screen::SurvivalOver { .. } => Some(RESULTS_THEME),
        Screen::Fight => Some(KEEP),
        Screen::Settings {
            from_fight: true, ..
        } => Some(KEEP),
        Screen::Settings { .. } => Some(MENU_THEME),
        Screen::Cutscene { .. } => Some(CUTSCENE_THEME),
        _ => None,
    }
}

impl App {
    pub(crate) async fn menu_bgm_tick(&mut self) {
        let want = theme_for(&self.screen);
        if want == CURRENT_THEME.with(|c| c.get()) {
            return;
        }
        CURRENT_THEME.with(|c| c.set(want));
        match want {
            Some(KEEP) => {}
            Some(theme) => {
                self.audio.reset_bgm();
                self.audio.play_music(theme).await;
            }
            None => self.audio.stop_music(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_non_fight_screen_has_music() {
        assert_eq!(
            theme_for(&Screen::Vs { t: 0.0, step: 0 }),
            Some(VERSUS_THEME)
        );
        assert_eq!(
            theme_for(&Screen::Results { winner: 0, cur: 0 }),
            Some(RESULTS_THEME)
        );
        assert_eq!(theme_for(&Screen::Story { t: 0.0 }), Some(MENU_THEME));
        assert_eq!(theme_for(&Screen::PlayerCard { tab: 0 }), Some(MENU_THEME));
        assert_eq!(theme_for(&Screen::Fight), Some(KEEP));
    }
}
