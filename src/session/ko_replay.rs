use std::collections::VecDeque;
use ume_engine::matchs::Match;

const MAX_FRAMES: usize = 120;
const MIN_FRAMES: usize = 24;
/// playback speed: advance one stored frame every SPEED_DIV ticks
const SPEED_DIV: u32 = 3;

#[derive(Clone)]
pub struct KoReplay {
    buf: VecDeque<Match>,
    active: bool,
    cursor: usize,
    hold: u32,
    saved: Option<Match>,
    pending_over: Option<usize>,
}

impl Default for KoReplay {
    fn default() -> Self {
        Self {
            buf: VecDeque::with_capacity(MAX_FRAMES),
            active: false,
            cursor: 0,
            hold: 0,
            saved: None,
            pending_over: None,
        }
    }
}

impl KoReplay {
    pub fn active(&self) -> bool {
        self.active
    }

    pub fn capture(&mut self, m: &Match, allow: bool) {
        if self.active || !allow {
            return;
        }
        if self.buf.len() == MAX_FRAMES {
            self.buf.pop_front();
        }
        self.buf.push_back(m.clone());
    }

    pub fn maybe_start(
        &mut self,
        m: &Match,
        won_by_ko: bool,
        round_over: bool,
        allow: bool,
    ) -> bool {
        if self.active || !allow || !won_by_ko || !round_over || self.buf.len() < MIN_FRAMES {
            return false;
        }
        self.saved = Some(m.clone());
        self.cursor = 0;
        self.hold = 0;
        self.active = true;
        true
    }

    pub fn defer_over(&mut self, winner: usize) {
        if self.active {
            self.pending_over = Some(winner);
        }
    }

    /// Returns Some(restored_end_match, pending_over) when replay finishes.
    pub fn advance(&mut self, current: &Match) -> Option<(Match, Option<usize>)> {
        if !self.active {
            return None;
        }
        let _ = current;
        self.hold += 1;
        if self.hold < SPEED_DIV {
            return None;
        }
        self.hold = 0;
        self.cursor += 1;
        if self.cursor >= self.buf.len() {
            let end = self
                .saved
                .take()
                .unwrap_or_else(|| self.buf.back().cloned().unwrap());
            let over = self.pending_over.take();
            self.active = false;
            self.buf.clear();
            self.cursor = 0;
            return Some((end, over));
        }
        None
    }

    pub fn frame(&self) -> Option<&Match> {
        if !self.active {
            return None;
        }
        self.buf.get(self.cursor)
    }

    pub fn label(&self) -> &'static str {
        "KO REPLAY"
    }
}

impl super::Session {
    pub(super) fn ko_replay_allowed(&self) -> bool {
        if self.is_replay || self.m.training {
            return false;
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if self.net.is_some() {
            return false;
        }
        true
    }

    pub(super) fn ko_replay_tick(&mut self) {
        self.vfx.slow_t = self.vfx.slow_t.max(0.15);
        if let Some((end, over)) = self.ko_replay.advance(&self.m.clone()) {
            self.m = end;
            if let Some(w) = over {
                self.over = Some(w);
            }
            return;
        }
        if let Some(m) = self.ko_replay.frame().cloned() {
            self.m = m;
        }
    }

    pub(super) fn draw_ko_replay_label(&self, ui: &crate::ui::Ui) {
        if !self.ko_replay.active() {
            return;
        }
        let a = 0.55 + (ui.t * 4.0).sin().abs() * 0.35;
        let c = crate::gfx::Color::new(1.0, 0.86, 0.28, a);
        ui.rect(
            470.0,
            58.0,
            340.0,
            44.0,
            crate::gfx::Color::new(0.0, 0.0, 0.0, 0.45 * a),
        );
        ui.text(
            "KO REPLAY",
            640.0,
            90.0,
            34.0,
            c,
            crate::ui::Align::Center,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk() -> Match {
        Match::new(
            ume_engine::common::common_def(),
            None,
            ume_engine::matchs::StageInfo::default(),
        )
    }

    #[test]
    fn ko_replay_starts_and_restores_end_state() {
        let mut r = KoReplay::default();
        for _ in 0..40 {
            r.capture(&mk(), true);
        }
        assert!(!r.active());
        let end = mk();
        assert!(r.maybe_start(&end, true, true, true));
        assert!(r.active());
        assert!(r.frame().is_some());
        let mut restored = None;
        for _ in 0..500 {
            if let Some((e, over)) = r.advance(&mk()) {
                restored = Some((e, over));
                break;
            }
        }
        assert!(restored.is_some());
        assert!(!r.active());
    }

    #[test]
    fn ko_replay_ignores_when_not_allowed_or_too_short() {
        let mut r = KoReplay::default();
        for _ in 0..10 {
            r.capture(&mk(), true);
        }
        assert!(!r.maybe_start(&mk(), true, true, true));
        let mut r2 = KoReplay::default();
        for _ in 0..40 {
            r2.capture(&mk(), true);
        }
        assert!(!r2.maybe_start(&mk(), false, true, true));
        assert!(!r2.maybe_start(&mk(), true, true, false));
    }
}
