use super::layout::{Layout, Rect, SCROLLBAR_W};
use super::rows::{MenuRows, ROW_GAP};
use super::state::PauseState;

impl<'a> MenuRows<'a> {
    pub(super) fn row_top(&self, index: usize) -> f32 {
        self.rows.iter().take(index).map(|(_, h)| h + ROW_GAP).sum()
    }

    pub(super) fn total_height(&self) -> f32 {
        let content: f32 = self.rows.iter().map(|(_, h)| h + ROW_GAP).sum();
        (content - ROW_GAP).max(0.0)
    }

    pub(super) fn max_scroll(&self, lay: &Layout) -> f32 {
        (self.total_height() - lay.list.h).max(0.0)
    }

    pub(super) fn row_rect(&self, lay: &Layout, index: usize, scroll: f32) -> Rect {
        let (_, h) = self.rows[index];
        let width = lay.list.w - SCROLLBAR_W - 6.0;
        Rect::new(
            lay.list.x,
            lay.list.y + self.row_top(index) - scroll,
            width,
            h,
        )
    }

    pub(super) fn hit_row(&self, lay: &Layout, scroll: f32, p: (f32, f32)) -> Option<usize> {
        if !lay.list.contains(p.0, p.1) {
            return None;
        }
        (0..self.rows.len()).find(|&i| {
            lay.list.contains(p.0, p.1) && self.row_rect(lay, i, scroll).contains(p.0, p.1)
        })
    }

    pub(super) fn settle_scroll(&self, st: &mut PauseState, lay: &Layout) {
        if st.follow {
            if let Some(index) = self.active_row(st) {
                let top = self.row_top(index);
                let mut bottom = top + self.rows[index].1;
                if st.ai_focus && self.ai_open() {
                    if let Some(next) = index.checked_add(1).filter(|next| *next < self.rows.len())
                    {
                        bottom = self.row_top(next) + self.rows[next].1;
                    }
                }
                let target = if top < st.scroll {
                    top
                } else if bottom > st.scroll + lay.list.h {
                    bottom - lay.list.h
                } else {
                    st.scroll
                };
                st.scroll += (target - st.scroll) * 0.4;
                if (target - st.scroll).abs() < 0.5 {
                    st.scroll = target;
                }
            }
        }
        st.scroll = st.scroll.clamp(0.0, self.max_scroll(lay));
    }
}
