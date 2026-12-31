use super::binding::{fresh_slot, held_slots};
use super::confirm::{confirm_step, needs_confirm, ConfirmLayout, ConfirmStep};
use super::layout::Layout;
use super::rows::MenuRows;
use super::state::{Action, Tab};
use crate::app::*;

pub(super) enum Outcome {
    None,
    Resume,
    Run(Action),
}

impl App {
    pub(super) fn pause_input(
        &mut self,
        lay: &Layout,
        name: &str,
        menu: &MenuRows,
        accept_nav: bool,
    ) -> Outcome {
        if self.pause.confirm.is_some() {
            return self.pause_confirm_input(accept_nav);
        }
        let held = held_slots(self.c.pad_info.iter().map(|p| p.bits), is_key_down);
        let key_slot = fresh_slot(held, self.c.shortcuts.prev[0]);
        self.c.shortcuts.prev[0] = held;
        for (i, t) in Tab::ALL.iter().enumerate() {
            let r = lay.tabs[i];
            if self.clicked_rect(r.x, r.y, r.w, r.h) {
                self.pause_set_tab(*t);
            }
        }
        if self.c.pressed(nav::LEFT) {
            self.pause_set_tab(self.pause.tab.step(-1));
        }
        if self.c.pressed(nav::RIGHT) {
            self.pause_set_tab(self.pause.tab.step(1));
        }
        let mut slot = key_slot;
        for (i, r) in lay.slots.iter().enumerate() {
            if self.clicked_rect(r.x, r.y, r.w, r.h) {
                if self.pause.tab == Tab::Moves {
                    slot = Some(i);
                } else {
                    self.pause_set_tab(Tab::Moves);
                }
            }
        }
        let touch_ok = accept_nav && self.c.touch.enabled && self.c.pressed(nav::OK);
        if slot.is_none() && touch_ok && self.pause.tab == Tab::Moves {
            slot = self.slot_for_selected(name, menu);
        }
        if self.pause.tab == Tab::Moves {
            self.pause_moves_input(lay, name, menu, slot, accept_nav);
        } else if let Some(out) = self.pause_actions_input(lay, accept_nav) {
            return out;
        }
        if accept_nav && self.c.pressed(nav::BACK) {
            return Outcome::Resume;
        }
        Outcome::None
    }

    fn pause_set_tab(&mut self, tab: Tab) {
        if tab != self.pause.tab {
            self.audio.sfx("select");
        }
        self.pause.switch_tab(tab);
    }

    fn pause_confirm_input(&mut self, accept_nav: bool) -> Outcome {
        let Some(action) = self.pause.confirm else {
            return Outcome::None;
        };
        if !accept_nav {
            return Outcome::None;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let p = self.ui.to_virtual(mouse_position().into());
            if let Some(yes) = ConfirmLayout::new(&Layout::new(self.ui.s)).hit(p.x, p.y) {
                return self.pause_confirm_finish(action, yes);
            }
        }
        let left = self.c.pressed(nav::LEFT | nav::UP);
        let right = self.c.pressed(nav::RIGHT | nav::DOWN);
        let ok = self.c.pressed(nav::OK);
        let back = self.c.pressed(nav::BACK);
        match confirm_step(action, self.pause.confirm_yes, left, right, ok, back) {
            ConfirmStep::Idle => Outcome::None,
            ConfirmStep::Toggled(yes) => {
                self.pause.confirm_yes = yes;
                self.audio.sfx("select");
                Outcome::None
            }
            ConfirmStep::Cancelled => {
                self.pause.clear_confirm();
                self.audio.sfx("back");
                Outcome::None
            }
            ConfirmStep::Accepted(act) => {
                self.pause.clear_confirm();
                self.audio.sfx("confirm");
                Outcome::Run(act)
            }
        }
    }

    fn pause_confirm_finish(&mut self, action: Action, yes: bool) -> Outcome {
        self.pause.clear_confirm();
        if yes {
            self.audio.sfx("confirm");
            Outcome::Run(action)
        } else {
            self.audio.sfx("back");
            Outcome::None
        }
    }

    fn pause_actions_input(&mut self, lay: &Layout, accept_nav: bool) -> Option<Outcome> {
        let training = self.mode == super::super::Mode::Training;
        let actions = self.pause.tab.actions(training);
        let n = actions.len();
        if self.c.pressed(nav::DOWN) {
            self.pause.cur = (self.pause.cur + 1) % n;
        }
        if self.c.pressed(nav::UP) {
            self.pause.cur = (self.pause.cur + n - 1) % n;
        }
        let mut ok = accept_nav && self.c.pressed(nav::OK);
        for i in 0..n {
            let r = lay.action_row(i, actions.len());
            if self.clicked_rect(r.x, r.y, r.w, r.h) {
                self.pause.cur = i;
                ok = true;
            }
        }
        ok.then(|| {
            let act = actions[self.pause.cur.min(n - 1)];
            if act == Action::Continue {
                self.audio.sfx("confirm");
                return Outcome::Resume;
            }
            if needs_confirm(act, training) {
                self.pause.arm_confirm(act);
                self.audio.sfx("select");
                Outcome::None
            } else {
                self.audio.sfx("confirm");
                Outcome::Run(act)
            }
        })
    }
}
