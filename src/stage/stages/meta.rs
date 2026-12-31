use crate::i18n::{get, Lang};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageMeta {
    pub id: &'static str,
    pub tagline: [&'static str; 3],
    pub element: [&'static str; 3],
    pub music: u32,
}

const fn m(
    id: &'static str,
    tagline: [&'static str; 3],
    element: [&'static str; 3],
    music: u32,
) -> StageMeta {
    StageMeta {
        id,
        tagline,
        element,
        music,
    }
}

mod meta_data_a;
mod meta_data_b;
mod meta_data_c;

pub fn meta(id: &str) -> Option<&'static StageMeta> {
    meta_data_a::META_A
        .iter()
        .chain(meta_data_b::META_B.iter())
        .chain(meta_data_c::META_C.iter())
        .find(|entry| entry.id == id)
}

pub fn tagline(id: &str) -> &'static str {
    let Some(entry) = meta(id) else {
        return "";
    };
    match get() {
        Lang::En => entry.tagline[1],
        Lang::Es => entry.tagline[2],
        _ => entry.tagline[0],
    }
}

pub fn element(id: &str) -> &'static str {
    let Some(entry) = meta(id) else {
        return "";
    };
    match get() {
        Lang::En => entry.element[1],
        Lang::Es => entry.element[2],
        _ => entry.element[0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_selectable_stage_has_complete_localized_metadata() {
        for stage in crate::stage_data::builtin_all() {
            let entry =
                meta(&stage.id).unwrap_or_else(|| panic!("missing metadata for {}", stage.id));
            for lang in 0..3 {
                assert!(
                    !entry.tagline[lang].trim().is_empty(),
                    "{} tagline {lang}",
                    stage.id
                );
                assert!(
                    !entry.element[lang].trim().is_empty(),
                    "{} element {lang}",
                    stage.id
                );
            }
        }
        assert!(meta("unknown").is_none());
        assert_eq!(tagline("unknown"), "");
    }
}
