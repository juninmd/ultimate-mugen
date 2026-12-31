use super::layout::Layout;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Game,
    Moves,
    System,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Continue,
    Restart,
    Change,
    Dummy,
    InfiniteTraining,
    TrainingSpeed,
    ResetPositions,
    SaveState,
    LoadState,
    ResetStats,
    FrameStep,
    Tutorial,
    Hitboxes,
    InputHistory,
    Settings,
    MainMenu,
}

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Game, Tab::Moves, Tab::System];

    pub fn index(self) -> usize {
        Tab::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn step(self, delta: i32) -> Tab {
        let n = Tab::ALL.len() as i32;
        Tab::ALL[(self.index() as i32 + delta).rem_euclid(n) as usize]
    }

    pub fn actions(self, training: bool) -> &'static [Action] {
        match self {
            Tab::Game if training => &[
                Action::Continue,
                Action::Restart,
                Action::Change,
                Action::Dummy,
                Action::InfiniteTraining,
                Action::TrainingSpeed,
                Action::ResetPositions,
                Action::SaveState,
                Action::LoadState,
                Action::FrameStep,
                Action::Tutorial,
            ],
            Tab::Game => &[Action::Continue, Action::Restart, Action::Change],
            Tab::Moves => &[],
            Tab::System if training => &[
                Action::Hitboxes,
                Action::InputHistory,
                Action::ResetStats,
                Action::Settings,
                Action::MainMenu,
            ],
            Tab::System => &[Action::Hitboxes, Action::Settings, Action::MainMenu],
        }
    }
}

pub struct PauseState {
    pub tab: Tab,
    pub cur: usize,
    pub move_cur: usize,
    pub ai_open: bool,
    pub ai_focus: bool,
    pub ai_open_t: f32,
    pub scroll: f32,
    pub open: f32,
    pub flash: [f32; 4],
    pub toast: Option<(String, f32)>,
    pub drag: Option<f32>,
    pub follow: bool,
    pub preview: (usize, f32),
    pub confirm: Option<Action>,
    pub confirm_yes: bool,
}

#[cfg(test)]
pub fn follow_target(scroll: f32, cur: usize, lay: &Layout) -> f32 {
    let top = cur as f32 * lay.pitch;
    let bottom = top + lay.row_h;
    if top < scroll {
        top
    } else if bottom > scroll + lay.list.h {
        bottom - lay.list.h
    } else {
        scroll
    }
}

impl PauseState {
    pub fn new() -> Self {
        PauseState {
            tab: Tab::Game,
            cur: 0,
            move_cur: 0,
            ai_open: false,
            ai_focus: false,
            ai_open_t: 0.0,
            scroll: 0.0,
            open: 0.0,
            flash: [0.0; 4],
            toast: None,
            drag: None,
            follow: true,
            preview: (usize::MAX, 0.0),
            confirm: None,
            confirm_yes: false,
        }
    }

    pub fn arm_confirm(&mut self, action: Action) {
        self.confirm = Some(action);
        self.confirm_yes = false;
    }

    pub fn clear_confirm(&mut self) {
        self.confirm = None;
        self.confirm_yes = false;
    }

    pub fn reset(&mut self) {
        *self = PauseState::new();
    }

    pub fn switch_tab(&mut self, tab: Tab) {
        if tab != self.tab {
            self.tab = tab;
            self.cur = 0;
            self.drag = None;
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.open = (self.open + dt * 6.0).min(1.0);
        let target = if self.ai_open { 1.0 } else { 0.0 };
        self.ai_open_t += (target - self.ai_open_t) * (dt * 10.0).clamp(0.0, 1.0);
        if (target - self.ai_open_t).abs() < 0.002 {
            self.ai_open_t = target;
        }
        self.preview.1 += dt;
        for f in &mut self.flash {
            *f = (*f - dt * 2.2).max(0.0);
        }
        if let Some((_, t)) = &mut self.toast {
            *t -= dt;
        }
        if self.toast.as_ref().is_some_and(|(_, t)| *t <= 0.0) {
            self.toast = None;
        }
    }

    #[cfg(test)]
    pub fn settle_scroll(&mut self, lay: &Layout, total: usize) {
        if self.follow {
            let target = follow_target(self.scroll, self.move_cur, lay);
            self.scroll += (target - self.scroll) * 0.4;
            if (target - self.scroll).abs() < 0.5 {
                self.scroll = target;
            }
        }
        self.scroll = self.scroll.clamp(0.0, lay.max_scroll(total));
    }

    pub fn ease(&self) -> f32 {
        1.0 - (1.0 - self.open).powi(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_is_reachable_once() {
        let all: Vec<Action> = Tab::ALL
            .iter()
            .flat_map(|t| t.actions(true).iter().copied())
            .collect();
        assert_eq!(all.len(), 16);
        assert!(!Tab::Game.actions(false).contains(&Action::Dummy));
        assert!(Tab::System.actions(true).contains(&Action::InputHistory));
        assert!(!Tab::System.actions(false).contains(&Action::InputHistory));
        assert!(!Tab::Game.actions(false).contains(&Action::InfiniteTraining));
        assert!(!Tab::Game.actions(false).contains(&Action::TrainingSpeed));
        assert!(Tab::Game.actions(true).contains(&Action::TrainingSpeed));
        assert!(!Tab::Game.actions(false).contains(&Action::ResetPositions));
        assert!(!Tab::Game.actions(false).contains(&Action::SaveState));
        assert!(!Tab::Game.actions(false).contains(&Action::LoadState));
        assert!(Tab::Game.actions(true).contains(&Action::SaveState));
        assert!(Tab::Game.actions(true).contains(&Action::LoadState));
        assert!(Tab::System.actions(true).contains(&Action::ResetStats));
        assert!(!Tab::System.actions(false).contains(&Action::ResetStats));
        assert!(!Tab::Game.actions(false).contains(&Action::FrameStep));
        assert!(!Tab::Game.actions(false).contains(&Action::Tutorial));
        for a in &all {
            assert_eq!(all.iter().filter(|b| *b == a).count(), 1);
        }
    }

    #[test]
    fn switching_tab_resets_the_cursor_only_when_it_changes() {
        let mut s = PauseState::new();
        s.cur = 2;
        s.switch_tab(Tab::Game);
        assert_eq!(s.cur, 2);
        s.switch_tab(Tab::System);
        assert_eq!(s.cur, 0);
    }

    #[test]
    fn cursor_scrolling_keeps_the_row_visible() {
        let lay = Layout::new(1.0);
        let mut s = PauseState::new();
        s.move_cur = 30;
        for _ in 0..60 {
            s.settle_scroll(&lay, 40);
        }
        let top = 30.0 * lay.pitch;
        assert!(top >= s.scroll && top + lay.row_h <= s.scroll + lay.list.h + 0.5);
        s.move_cur = 0;
        for _ in 0..60 {
            s.settle_scroll(&lay, 40);
        }
        assert_eq!(s.scroll, 0.0);
    }

    #[test]
    fn manual_scroll_is_clamped_and_not_dragged_back() {
        let lay = Layout::new(1.0);
        let mut s = PauseState::new();
        s.follow = false;
        s.scroll = 9999.0;
        s.settle_scroll(&lay, 40);
        assert_eq!(s.scroll, lay.max_scroll(40));
        s.scroll = -50.0;
        s.settle_scroll(&lay, 40);
        assert_eq!(s.scroll, 0.0);
    }
}
