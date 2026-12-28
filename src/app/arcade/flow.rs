use crate::app::{App, Mode, Pending, Screen};

pub(crate) fn intro_back_returns_to_select(kind: u8) -> bool {
    kind == 0
}

pub(crate) fn versus_back_cancels_arcade(mode: Mode) -> bool {
    mode == Mode::Arcade
}

pub(crate) fn stage_select_for_mode(mode: Mode) -> bool {
    mode != Mode::Arcade
}

impl App {
    pub(crate) fn arcade_end_run(&mut self) {
        self.leave_the_puppet();
        self.arcade = None;
        self.ending_shown = false;
        self.pending = Pending::default();
    }

    pub(crate) fn arcade_first_storyboard_active(&self) -> bool {
        self.arcade.as_ref().and_then(|run| run.storyboard_after)
            == Some(crate::app::arcade::storyboard::After::FirstFight)
    }

    pub(crate) fn arcade_cancel_to_select(&mut self) -> Screen {
        self.replaying = None;
        self.session = None;
        self.team = None;
        self.team_pick.clear();
        self.arcade_end_run();
        self.audio.sfx("back");
        Screen::Select {
            cur: [self.sel.0, self.sel.1],
            picking: 0,
            picked: [None, None],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{intro_back_returns_to_select, versus_back_cancels_arcade};
    use crate::app::Mode;

    #[test]
    fn arcade_intro_back_returns_to_select_instead_of_skipping_into_a_match() {
        assert!(intro_back_returns_to_select(0));
        for kind in 1..=20 {
            assert!(!intro_back_returns_to_select(kind));
        }
    }

    #[test]
    fn versus_back_only_cancels_arcade_runs() {
        assert!(versus_back_cancels_arcade(Mode::Arcade));
        for mode in [
            Mode::Cpu,
            Mode::Versus,
            Mode::Training,
            Mode::Survival,
            Mode::TeamSeq,
            Mode::TeamSimul,
            Mode::TeamTag,
            Mode::Story,
        ] {
            assert!(!versus_back_cancels_arcade(mode), "{mode:?}");
        }
    }
}
