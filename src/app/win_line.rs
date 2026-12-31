use super::*;
use crate::registry::Src;
use ume_engine::speech::Moment;

const LINE_X: f32 = 310.0;
const LINE_Y: f32 = 612.0;
const LINE_W: f32 = 430.0;
const LINE_ROWS: usize = 4;

impl App {
    pub(super) fn win_line(&self, i: usize) -> Option<String> {
        let Src::Native(nc) = &self.reg.chars[i].src else {
            return None;
        };
        let pick = self.session.as_ref().map_or(0, |s| s.m.game_time as usize);
        let spoken = nc
            .speech
            .say(Moment::Win, crate::profile::lang(), pick)
            .map(str::to_string);
        spoken
            .or_else(|| {
                nc.win_quote
                    .as_deref()
                    .map(|quote| crate::i18n::fighter_lines::shown(quote).to_string())
            })
            .filter(|line| !line.is_empty())
    }

    pub(super) fn draw_win_line(&self, i: usize, accent: Color) {
        let Some(line) = self.win_line(i) else { return };
        let mut lines = crate::profile::wrap(&format!("\"{line}\""), LINE_W - 36.0, |s| {
            self.ui.measure(s, 17.0, true)
        });
        lines.truncate(LINE_ROWS);
        let height = 14.0 + lines.len() as f32 * 21.0;
        self.glass(
            LINE_X - LINE_W / 2.0,
            LINE_Y - height,
            LINE_W,
            height,
            accent,
            0.95,
        );
        for (n, text) in lines.iter().enumerate() {
            self.ui.text(
                text,
                LINE_X,
                LINE_Y - height + 24.0 + n as f32 * 21.0,
                17.0,
                WHITE,
                Align::Center,
                true,
            );
        }
    }
}
