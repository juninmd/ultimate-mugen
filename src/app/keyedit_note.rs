use crate::keybinds::Conflicts;

pub(crate) fn conflict_note(c: Conflicts) -> String {
    let mut note = String::new();
    if let Some(j) = c.swapped_with {
        note += &format!(
            " · {} {}",
            crate::i18n::tr3("troca com", "swapped with", "intercambiada con"),
            crate::keybinds::action_label(j)
        );
    }
    if let Some((player, j)) = c.shared_with {
        note += &format!(
            " · {} P{} ({})",
            crate::i18n::tr3(
                "ATENÇÃO: também usada por",
                "WARNING: also used by",
                "ATENCIÓN: también la usa"
            ),
            player + 1,
            crate::keybinds::action_label(j)
        );
    }
    note
}

pub(crate) fn reset_press(
    keys: &mut crate::keybinds::KeyMap,
    slot: usize,
    armed: &mut bool,
) -> String {
    use crate::i18n::tr3;
    let player = format!("{} {}", tr3("Jogador", "Player", "Jugador"), slot + 1);
    if !confirm_reset(armed) {
        let ask = tr3(
            "Del de novo restaura o padrão (outra tecla cancela).",
            "Del again resets to default (any other key cancels).",
            "Supr otra vez restaura por defecto (otra tecla cancela).",
        );
        return format!("{player}: {ask}");
    }
    keys.reset_slot(slot);
    keys.save();
    format!(
        "{player} {}",
        tr3(
            "restaurado ao padrão.",
            "reset to default.",
            "restaurado por defecto."
        )
    )
}

fn confirm_reset(armed: &mut bool) -> bool {
    let confirmed = *armed;
    *armed = !confirmed;
    confirmed
}

#[cfg(test)]
mod tests {
    use super::confirm_reset;

    #[test]
    fn the_first_delete_only_asks_and_the_second_resets() {
        let mut armed = false;
        assert!(!confirm_reset(&mut armed));
        assert!(armed);
        assert!(confirm_reset(&mut armed));
        assert!(!armed);
    }
}
