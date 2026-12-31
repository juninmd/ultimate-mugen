use crate::i18n::tr3;
use std::cell::Cell;

thread_local! {
    static PICK: Cell<usize> = const { Cell::new(0) };
}

fn order() -> Vec<Option<u32>> {
    let epic = crate::audio::score::first_epic();
    let total = crate::audio::score::theme_count();
    std::iter::once(None)
        .chain((epic..total).chain(0..epic).map(Some))
        .collect()
}

pub(super) fn picked() -> Option<u32> {
    order().get(PICK.with(Cell::get)).copied().flatten()
}

pub(super) fn resolve(stage_music: u32) -> u32 {
    picked().unwrap_or(stage_music)
}

pub(super) fn cycle(step: isize) {
    let n = order().len() as isize;
    PICK.with(|p| p.set((p.get() as isize + step).rem_euclid(n) as usize));
}

pub(super) fn label() -> String {
    let Some(id) = picked() else {
        return tr3(
            "Automática (do cenário)",
            "Auto (stage track)",
            "Automática (del escenario)",
        )
        .to_string();
    };
    let epic = crate::audio::score::first_epic();
    if id >= epic {
        format!("{} {}", tr3("Épica", "Epic", "Épica"), id - epic + 1)
    } else {
        format!("{} {}", tr3("Tema", "Theme", "Tema"), id + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_visits_auto_epics_then_classics_and_wraps() {
        let n = order().len();
        assert_eq!(picked(), None);
        cycle(1);
        assert_eq!(picked(), Some(crate::audio::score::first_epic()));
        cycle(-1);
        assert_eq!(picked(), None);
        cycle(n as isize);
        assert_eq!(picked(), None);
        assert_eq!(resolve(7), 7);
    }

    #[test]
    fn epic_tracks_render_audio() {
        let epic = crate::audio::score::first_epic();
        for id in epic..crate::audio::score::theme_count() {
            let pcm = crate::audio::score::music(id);
            assert!(pcm.len() > 44_100 && pcm.iter().any(|s| s.abs() > 0.01));
        }
    }
}
