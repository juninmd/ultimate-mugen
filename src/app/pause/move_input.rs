use super::binding::{ok_slot, toggle, Bound};
use super::layout::Layout;
use super::rows::{MenuRows, RowKind};
use crate::app::*;
use ume_engine::chardef::MoveInfo;

impl App {
    pub(super) fn pause_moves_input(
        &mut self,
        lay: &Layout,
        name: &str,
        menu: &MenuRows,
        slot: Option<usize>,
        accept_nav: bool,
    ) {
        if menu.rows.is_empty() {
            return;
        }
        let before = self.pause.move_cur;
        let down = self.c.pressed(nav::DOWN);
        let up = self.c.pressed(nav::UP);
        if down {
            menu.step(&mut self.pause, 1);
        }
        if up {
            menu.step(&mut self.pause, -1);
        }
        if down || up {
            self.pause.follow = true;
        }
        let ok = accept_nav && self.c.pressed(nav::OK);
        if ok && self.pause.ai_focus && menu.toggle_ai(&mut self.pause) {
            self.audio.sfx("select");
        }
        for i in 0..menu.rows.len() {
            let row = menu.row_rect(lay, i, self.pause.scroll);
            if !lay.list.contains(row.x + 4.0, row.y + row.h / 2.0)
                || !self.clicked_rect(row.x, row.y, row.w, row.h)
            {
                continue;
            }
            self.activate_row(menu, i);
        }
        let dpi = dpi_scale().max(0.01);
        if let Some(point) = touches()
            .into_iter()
            .find(|t| t.phase == TouchPhase::Started)
            .map(|t| self.ui.to_virtual(t.position / dpi))
        {
            if lay.list.contains(point.x, point.y) {
                if let Some(i) = menu.hit_row(lay, self.pause.scroll, (point.x, point.y)) {
                    self.activate_row(menu, i);
                }
            }
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.pause.scroll -= wheel.signum() * lay.pitch * 1.5;
            self.pause.follow = false;
        }
        self.pause_drag(lay);
        if self.pause.move_cur != before {
            self.pause.follow = true;
        }
        menu.settle_scroll(&mut self.pause, lay);
        if let Some(slot) = slot {
            if !self.pause.ai_focus {
                if let Some(entry) = menu.selected(&self.pause) {
                    let mv: &MoveInfo = entry.mv;
                    let bound = toggle(&mut self.c.shortcuts, name, slot, &mv.command);
                    self.c.shortcuts.save();
                    self.audio.sfx("select");
                    let (index, text) = match bound {
                        Bound::Set(i) => (
                            i,
                            format!(
                                "{} -> {}",
                                crate::i18n::fighter_lines::shown(&mv.name),
                                i + 1
                            ),
                        ),
                        Bound::Cleared(i) => (
                            i,
                            format!(
                                "{} x {}",
                                crate::i18n::fighter_lines::shown(&mv.name),
                                i + 1
                            ),
                        ),
                    };
                    self.pause.flash[index] = 1.0;
                    self.pause.toast = Some((text, 2.2));
                }
            }
        }
    }

    fn pause_drag(&mut self, lay: &Layout) {
        let Some(pos) = self.drag_pointer() else {
            self.pause.drag = None;
            return;
        };
        match self.pause.drag {
            Some(last) => {
                self.pause.scroll -= pos.y - last;
                if (pos.y - last).abs() > 0.5 {
                    self.pause.follow = false;
                }
                self.pause.drag = Some(pos.y);
            }
            None if lay.list.contains(pos.x, pos.y) => self.pause.drag = Some(pos.y),
            None => {}
        }
    }

    fn drag_pointer(&self) -> Option<Vec2> {
        let dpi = dpi_scale().max(0.01);
        let finger = touches()
            .into_iter()
            .find(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled));
        match finger {
            Some(t) => Some(self.ui.to_virtual(t.position / dpi)),
            None if is_mouse_button_down(MouseButton::Left) => {
                Some(self.ui.to_virtual(mouse_position().into()))
            }
            None => None,
        }
    }

    fn activate_row(&mut self, menu: &MenuRows, index: usize) {
        match menu.rows[index].0 {
            RowKind::AiToggle => {
                self.pause.ai_focus = true;
                if menu.toggle_ai(&mut self.pause) {
                    self.audio.sfx("select");
                }
                self.pause.follow = true;
            }
            RowKind::Move { vis, .. } => {
                self.pause.ai_focus = false;
                self.pause.move_cur = vis;
                self.pause.follow = true;
            }
            RowKind::Header(_, _) => {}
        }
    }

    pub(super) fn slot_for_selected(&self, name: &str, menu: &MenuRows) -> Option<usize> {
        if self.pause.ai_focus {
            return None;
        }
        menu.selected(&self.pause)
            .map(|entry| ok_slot(&self.c.shortcuts, name, &entry.mv.command))
    }
}
