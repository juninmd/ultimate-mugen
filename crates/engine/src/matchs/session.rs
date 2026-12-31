use super::Match;

/// Match-level state read by the Ikemen triggers `GameMode`, `IsHost` and `ConsecutiveWins`.
#[derive(Clone, Debug, Default)]
pub struct Session {
    /// Mode name set by the host app (for example "versus"); empty when the app never set one.
    pub game_mode: String,
    /// True on the netplay host; always false offline.
    pub is_host: bool,
    /// Consecutive rounds won per side, reset when the other side wins or the round is drawn.
    pub win_streak: [i32; 2],
}

impl Session {
    pub fn record_round(&mut self, winner_side: i32) {
        match winner_side {
            0 | 1 => {
                let w = winner_side as usize;
                self.win_streak[w] += 1;
                self.win_streak[1 - w] = 0;
            }
            -2 => self.win_streak = [0, 0],
            _ => {}
        }
    }

    pub fn reset_streaks(&mut self) {
        self.win_streak = [0, 0];
    }
}

impl Match {
    pub fn set_game_mode(&mut self, mode: &str) {
        self.session.game_mode.clear();
        self.session.game_mode.push_str(mode);
    }

    pub fn set_host(&mut self, host: bool) {
        self.session.is_host = host;
    }
}
