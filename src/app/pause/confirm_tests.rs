use super::confirm::*;
use super::layout::Layout;
use super::state::Action;

#[test]
fn destructive_actions_ask_for_confirmation_but_training_restart_does_not() {
    assert!(needs_confirm(Action::MainMenu, false));
    assert!(needs_confirm(Action::Change, false));
    assert!(needs_confirm(Action::Restart, false));
    assert!(!needs_confirm(Action::Restart, true));
    assert!(!needs_confirm(Action::Continue, false));
    assert!(!needs_confirm(Action::Dummy, true));
    assert!(!needs_confirm(Action::Hitboxes, false));
    assert!(!needs_confirm(Action::ResetStats, true));
}

#[test]
fn dialog_starts_safe_and_only_accepts_after_moving_to_confirm() {
    let action = Action::MainMenu;
    assert_eq!(
        confirm_step(action, false, false, false, true, false),
        ConfirmStep::Cancelled
    );
    assert_eq!(
        confirm_step(action, false, false, true, false, false),
        ConfirmStep::Toggled(true)
    );
    assert_eq!(
        confirm_step(action, true, false, false, true, false),
        ConfirmStep::Accepted(action)
    );
    assert_eq!(
        confirm_step(action, true, true, false, true, false),
        ConfirmStep::Cancelled
    );
    assert_eq!(
        confirm_step(action, true, false, false, true, true),
        ConfirmStep::Cancelled
    );
    assert_eq!(
        confirm_step(action, true, true, false, false, false),
        ConfirmStep::Toggled(false)
    );
}

#[test]
fn buttons_are_inside_the_card_and_do_not_overlap() {
    for scale in [1.0, 1.25] {
        let lay = Layout::new(scale);
        let cl = ConfirmLayout::new(&lay);
        assert!(cl.card.x >= 0.0 && cl.card.right() <= crate::ui::VW);
        assert!(cl.card.y >= 0.0 && cl.card.bottom() <= crate::ui::VH);
        assert!(!cl.cancel.overlaps(&cl.accept));
        assert!(
            cl.card.contains(cl.cancel.x, cl.cancel.y)
                && cl.card.contains(cl.accept.right(), cl.accept.bottom())
        );
        assert_eq!(cl.hit(cl.cancel.x + 4.0, cl.cancel.y + 4.0), Some(false));
        assert_eq!(cl.hit(cl.accept.x + 4.0, cl.accept.y + 4.0), Some(true));
        assert_eq!(cl.hit(cl.card.x + 4.0, cl.card.y + 4.0), None);
    }
}
