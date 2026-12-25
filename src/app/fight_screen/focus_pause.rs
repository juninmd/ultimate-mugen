pub(super) fn should_pause(
    focus_lost: bool,
    already_paused: bool,
    replaying: bool,
    online: bool,
) -> bool {
    focus_lost && !already_paused && !replaying && !online
}

pub(super) fn escape_toggles_pause(paused: bool, confirm_open: bool) -> bool {
    !(paused && confirm_open)
}

#[cfg(test)]
mod tests {
    use super::{escape_toggles_pause, should_pause};

    #[test]
    fn pauses_a_running_local_fight_when_focus_is_lost() {
        assert!(should_pause(true, false, false, false));
    }

    #[test]
    fn ignores_focus_changes_while_paused_replaying_or_online() {
        assert!(!should_pause(false, false, false, false));
        assert!(!should_pause(true, true, false, false));
        assert!(!should_pause(true, false, true, false));
        assert!(!should_pause(true, false, false, true));
    }

    #[test]
    fn escape_cancels_a_confirm_dialog_before_resuming_the_fight() {
        assert!(!escape_toggles_pause(true, true));
        assert!(escape_toggles_pause(true, false));
        assert!(escape_toggles_pause(false, false));
    }
}
