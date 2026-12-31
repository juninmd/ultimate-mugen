use std::cell::Cell;
use ume_engine::chardef::Source;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;
use ume_engine::speech::Moment;

pub(super) fn speaks(f: &Fighter) -> bool {
    !matches!(f.def.source, Source::Mugen)
        || !f.def.intro.is_empty()
        || !f.base_def.speech.is_empty()
}

thread_local! {
    static PICK: Cell<(i32, usize)> = const { Cell::new((i32::MAX, 0)) };
}
pub(super) fn pick(m: &Match) -> usize {
    PICK.with(|cell| {
        let (last, chosen) = cell.get();
        let chosen = if m.round_time < last {
            m.rng as usize
        } else {
            chosen
        };
        cell.set((m.round_time, chosen));
        chosen
    })
}

pub(super) fn line(f: &Fighter, other: &Fighter, answer: bool, pick: usize) -> String {
    let lang = crate::i18n::get().code();
    if let Some(line) = f
        .base_def
        .rivals
        .line_in(&other.base_def.rivals.id, answer, lang)
    {
        return crate::i18n::fighter_lines::shown(line).to_string();
    }
    if let Some(line) =
        f.base_def
            .speech
            .say(Moment::Intro, lang, pick.wrapping_add(usize::from(answer)))
    {
        return line.to_string();
    }
    let own = &f.def.intro;
    if !own.is_empty() && !(answer && *own == other.def.intro) {
        return crate::i18n::fighter_lines::shown(own).to_string();
    }
    let hash = f
        .def
        .display_name
        .bytes()
        .fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
    crate::easter::toml_config::generic_taunt(answer, hash).to_string()
}

#[cfg(test)]
#[path = "face_off_tests.rs"]
mod tests;
