use super::layout::{Layout, Rect};
use super::state::Action;

pub(super) fn needs_confirm(action: Action, training: bool) -> bool {
    match action {
        Action::Restart => !training,
        Action::Change | Action::MainMenu => true,
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ConfirmStep {
    Idle,
    Toggled(bool),
    Cancelled,
    Accepted(Action),
}

pub(super) fn confirm_step(
    action: Action,
    yes: bool,
    left: bool,
    right: bool,
    ok: bool,
    back: bool,
) -> ConfirmStep {
    if back {
        return ConfirmStep::Cancelled;
    }
    let mut yes = yes;
    let mut toggled = false;
    if left && yes {
        yes = false;
        toggled = true;
    }
    if right && !yes {
        yes = true;
        toggled = true;
    }
    if ok {
        return if yes {
            ConfirmStep::Accepted(action)
        } else {
            ConfirmStep::Cancelled
        };
    }
    if toggled {
        ConfirmStep::Toggled(yes)
    } else {
        ConfirmStep::Idle
    }
}

pub(super) struct ConfirmLayout {
    pub card: Rect,
    pub cancel: Rect,
    pub accept: Rect,
}

impl ConfirmLayout {
    pub fn new(lay: &Layout) -> Self {
        let f = lay.font;
        let w = (lay.panel.w - 48.0).min(620.0);
        let h = 260.0 * f;
        let cx = lay.panel.x + lay.panel.w * 0.5;
        let cy = lay.panel.y + lay.panel.h * 0.5;
        let card = Rect::new(cx - w * 0.5, cy - h * 0.5, w, h);
        let pad = 24.0;
        let gap = 16.0;
        let bw = (w - pad * 2.0 - gap) * 0.5;
        let bh = 56.0 * f;
        let by = card.y + 148.0 * f;
        let cancel = Rect::new(card.x + pad, by, bw, bh);
        let accept = Rect::new(cancel.right() + gap, by, bw, bh);
        ConfirmLayout {
            card,
            cancel,
            accept,
        }
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<bool> {
        if self.accept.contains(x, y) {
            Some(true)
        } else if self.cancel.contains(x, y) {
            Some(false)
        } else {
            None
        }
    }
}
