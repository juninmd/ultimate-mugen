use super::layout::Layout;
use super::state::PauseState;
use ume_engine::chardef::{CharDef, MoveInfo};
use ume_engine::move_class::{category, MoveCategory};
use ume_engine::move_order::MoveSections;

pub(super) const ROW_GAP: f32 = 4.0;
const HEADER_H: f32 = 24.0;
const TOGGLE_H: f32 = 34.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Physical,
    Energy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Header(Section, usize),
    Move {
        vis: usize,
        category: MoveCategory,
        ai: bool,
    },
    AiToggle,
}

#[derive(Clone, Copy)]
pub struct MenuMove<'a> {
    pub mv: &'a MoveInfo,
    pub category: MoveCategory,
    pub ai: bool,
}

pub struct MenuRows<'a> {
    pub visible: Vec<MenuMove<'a>>,
    pub rows: Vec<(RowKind, f32)>,
    pub playable_len: usize,
    pub ai_len: usize,
}

impl<'a> MenuRows<'a> {
    pub fn new(def: &CharDef, lay: &Layout, sections: &MoveSections<'a>, ai_open: bool) -> Self {
        let mut visible = Vec::new();
        let mut rows = Vec::new();
        let header_h = HEADER_H * lay.font.max(1.0);
        let toggle_h = TOGGLE_H * lay.font.max(1.0);
        let move_h = lay.row_h;
        if !sections.physical.is_empty() {
            rows.push((
                RowKind::Header(Section::Physical, sections.physical.len()),
                header_h,
            ));
            for mv in &sections.physical {
                let vis = visible.len();
                visible.push(MenuMove {
                    mv,
                    category: MoveCategory::Physical,
                    ai: false,
                });
                rows.push((
                    RowKind::Move {
                        vis,
                        category: MoveCategory::Physical,
                        ai: false,
                    },
                    move_h,
                ));
            }
        }
        if !sections.energy.is_empty() {
            rows.push((
                RowKind::Header(Section::Energy, sections.energy.len()),
                header_h,
            ));
            for mv in &sections.energy {
                let vis = visible.len();
                visible.push(MenuMove {
                    mv,
                    category: MoveCategory::Energy,
                    ai: false,
                });
                rows.push((
                    RowKind::Move {
                        vis,
                        category: MoveCategory::Energy,
                        ai: false,
                    },
                    move_h,
                ));
            }
        }
        let playable_len = visible.len();
        let ai_len = sections.ai.len();
        if ai_len > 0 {
            rows.push((RowKind::AiToggle, toggle_h));
            if ai_open {
                for mv in &sections.ai {
                    let vis = visible.len();
                    let cat = category(def, mv);
                    visible.push(MenuMove {
                        mv,
                        category: cat,
                        ai: true,
                    });
                    rows.push((
                        RowKind::Move {
                            vis,
                            category: cat,
                            ai: true,
                        },
                        move_h,
                    ));
                }
            }
        }
        MenuRows {
            visible,
            rows,
            playable_len,
            ai_len,
        }
    }

    pub fn toggle_row(&self) -> Option<usize> {
        self.rows
            .iter()
            .position(|(k, _)| matches!(k, RowKind::AiToggle))
    }

    pub fn move_row(&self, vis: usize) -> Option<usize> {
        self.rows
            .iter()
            .position(|(k, _)| matches!(k, RowKind::Move { vis: v, .. } if *v == vis))
    }

    pub fn active_row(&self, st: &PauseState) -> Option<usize> {
        if st.ai_focus {
            return self.toggle_row();
        }
        if self.visible.is_empty() {
            return None;
        }
        let vis = st.move_cur.min(self.visible.len() - 1);
        self.move_row(vis)
    }

    pub fn item_count(&self) -> usize {
        self.playable_len
            + if self.ai_len > 0 {
                1 + if self.ai_open() { self.ai_len } else { 0 }
            } else {
                0
            }
    }

    pub(super) fn ai_open(&self) -> bool {
        self.rows
            .iter()
            .any(|(k, _)| matches!(k, RowKind::Move { ai: true, .. }))
    }

    pub fn current_item(&self, st: &PauseState) -> usize {
        if self.item_count() == 0 {
            return 0;
        }
        if self.ai_len > 0 && st.ai_focus {
            return self.playable_len;
        }
        if self.ai_open() && st.move_cur >= self.playable_len {
            return self.playable_len + 1 + (st.move_cur - self.playable_len).min(self.ai_len - 1);
        }
        if self.playable_len == 0 {
            return 0;
        }
        st.move_cur.min(self.playable_len - 1)
    }

    pub fn step(&self, st: &mut PauseState, delta: i32) {
        let total = self.item_count();
        if total == 0 {
            st.ai_focus = false;
            st.move_cur = 0;
            return;
        }
        let cur = self.current_item(st) as i32;
        let next = (cur + delta).rem_euclid(total as i32) as usize;
        self.apply_item(st, next);
    }

    pub fn apply_item(&self, st: &mut PauseState, item: usize) {
        if self.ai_len > 0 && item == self.playable_len {
            st.ai_focus = true;
            st.move_cur = st.move_cur.min(self.playable_len.saturating_sub(1));
            return;
        }
        st.ai_focus = false;
        if self.ai_open() && item > self.playable_len {
            st.move_cur = self.playable_len + (item - self.playable_len - 1).min(self.ai_len - 1);
        } else {
            st.move_cur = item.min(self.playable_len.saturating_sub(1));
        }
    }

    pub fn toggle_ai(&self, st: &mut PauseState) -> bool {
        if self.ai_len == 0 {
            return false;
        }
        st.ai_open = !st.ai_open;
        st.ai_focus = true;
        if !st.ai_open && st.move_cur >= self.playable_len {
            st.move_cur = self.playable_len.saturating_sub(1);
        }
        true
    }

    pub fn selected(&self, st: &PauseState) -> Option<MenuMove<'a>> {
        if self.visible.is_empty() || st.ai_focus {
            return self
                .visible
                .get(st.move_cur.min(self.visible.len().saturating_sub(1)))
                .copied();
        }
        self.visible
            .get(st.move_cur.min(self.visible.len() - 1))
            .copied()
    }
}

#[cfg(test)]
#[path = "rows_tests.rs"]
mod tests;
