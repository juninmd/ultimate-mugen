use super::*;
use std::cell::Cell;

mod card;
mod carousel;
mod cursor;
mod epic;
mod filter;
mod footer;
mod hero;
mod marks;

const COLS: usize = 4;
const PAGE: usize = 8;
const PREVIEW_DWELL: f32 = 0.12;
const PREVIEW_KEEP: usize = 24;

thread_local! {
    static RESTED: Cell<(usize, f32)> = const { Cell::new((usize::MAX, 0.0)) };
    static TRIMMED_ROW: Cell<usize> = const { Cell::new(usize::MAX) };
}

impl App {
    pub(crate) fn open_stages(&mut self, cur: usize) {
        if !super::arcade::stage_select_for_mode(self.mode) {
            self.begin_arcade_first_fight();
            return;
        }
        self.set_stage_filter(0, "");
        self.screen = Screen::Stages { cur };
    }

    pub(super) fn stages(&mut self) {
        let Screen::Stages { mut cur } = self.screen else {
            return;
        };
        let typing = self.stage_typing();
        let view = self.stage_view();
        let n = view.len();
        let mut pos = view
            .iter()
            .position(|&v| v == cur)
            .unwrap_or(usize::from(n > 1));
        let old = pos;
        if !typing {
            let mut jump = |by: isize| pos = (pos as isize + by).rem_euclid(n as isize) as usize;
            if self.c.pressed(nav::RIGHT) {
                jump(1)
            }
            if self.c.pressed(nav::LEFT) {
                jump(-1)
            }
            if self.c.pressed(nav::DOWN) {
                pos = (pos + COLS).min(n - 1)
            }
            if self.c.pressed(nav::UP) {
                pos = pos.saturating_sub(COLS)
            }
            if is_key_pressed(KeyCode::PageDown) {
                pos = (pos + PAGE).min(n - 1)
            }
            if is_key_pressed(KeyCode::PageUp) {
                pos = pos.saturating_sub(PAGE)
            }
            if is_key_pressed(KeyCode::Home) {
                pos = 0
            }
            if is_key_pressed(KeyCode::End) {
                pos = n - 1
            }
        }
        let wheel = mouse_wheel().1;
        if wheel > 0.0 {
            pos = pos.saturating_sub(1);
        } else if wheel < 0.0 {
            pos = (pos + 1).min(n - 1);
        }
        let mut toggled_away = false;
        if !typing && view[pos] > 0 {
            let (x, y, w, h) = marks::stage_fav_button_rect();
            if self.clicked_rect(x, y, w, h) || is_key_pressed(KeyCode::F) {
                let on = self.toggle_stage_favorite(view[pos] - 1);
                if filter::stage_filter() == filter::STAGE_FILTER_FAVORITES && !on {
                    pos = 0;
                    toggled_away = true;
                }
            }
        }
        let rested = RESTED.with(|r| {
            let (at, t) = r.get();
            let t = if at == pos { t + get_frame_time() } else { 0.0 };
            r.set((pos, t));
            t >= PREVIEW_DWELL
        });
        let mut requested = false;
        self.stage_hero(view[pos], &mut requested);
        self.stage_epic_header();
        self.stage_header();
        self.stage_counter(&view, pos);
        self.stage_favorite_button(view[pos]);
        if !typing && is_key_pressed(KeyCode::M) {
            super::music_pick::cycle(1);
            self.audio.sfx("select");
        }
        let mut ok = !typing && self.c.pressed(nav::OK | nav::START);
        if let Some(k) = self.stage_carousel(&view, pos, rested, &mut requested) {
            ok |= k == pos;
            pos = k;
        }
        if pos != old && !toggled_away {
            self.audio.sfx("select");
        }
        self.stage_row = pos / PAGE;
        self.trim_far_previews(&view);
        self.stage_footer(&view, pos);
        cur = view[pos];
        if ok && n > 1 {
            let pool: Vec<usize> = if view.len() > 1 {
                view[1..].iter().map(|v| v - 1).collect()
            } else {
                (0..self.reg.stages.len()).collect()
            };
            self.sel.2 = if cur == 0 {
                pool[(get_time() * 7.0) as usize % pool.len()]
            } else {
                cur - 1
            };
            self.note_recent_stage(self.sel.2);
            self.go(Screen::Vs { t: 0.0, step: 0 });
            return;
        }
        if !typing && self.c.pressed(nav::BACK) {
            self.screen = Screen::Select {
                cur: [self.sel.0, self.sel.1],
                picking: 0,
                picked: [None, None],
            };
            return;
        }
        self.screen = Screen::Stages { cur };
    }
}

#[cfg(test)]
mod tests {
    use crate::app::arcade::stage_select_for_mode;
    use crate::app::Mode;

    #[test]
    fn arcade_skips_stage_select_while_other_modes_keep_it() {
        assert!(!stage_select_for_mode(Mode::Arcade));
        for mode in [
            Mode::Versus,
            Mode::Cpu,
            Mode::Training,
            Mode::Survival,
            Mode::TeamSeq,
            Mode::TeamSimul,
            Mode::TeamTag,
            Mode::Watch,
            Mode::Story,
            Mode::Tower,
            Mode::Tournament,
        ] {
            assert!(stage_select_for_mode(mode), "{mode:?}");
        }
    }
}
