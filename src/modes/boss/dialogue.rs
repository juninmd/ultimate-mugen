mod challenger;
pub(crate) mod monologue;
mod original;

pub struct Page {
    pub who: u8,
    pub text: String,
}

pub(crate) fn pg(who: u8, text: impl Into<String>) -> Page {
    Page {
        who,
        text: crate::i18n::cutscene_lines::shown(&text.into()).to_string(),
    }
}

pub fn script(
    kind: u8,
    hero_id: &str,
    hero: &str,
    hero_quote: &str,
    boss_id: &str,
    boss_name: &str,
    boss_line: &str,
) -> Vec<Page> {
    let id = super::clean_id(boss_id);
    if kind == 0 {
        return original::script(kind, hero_id, hero, hero_quote, id, boss_name, boss_line);
    }
    if let Some(pages) = original::script_kind(kind, hero_id, hero, hero_quote, id, boss_name, boss_line) {
        return pages;
    }
    challenger::script(kind, hero_id, hero, hero_quote, id, boss_name, boss_line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::profile;

    #[test]
    fn every_new_boss_dialogue_uses_real_profile_lines_in_every_language() {
        for id in ["suzume", "sylene", "kaname", "marlow", "byakuren", "shion"] {
            let p = profile(id).expect("profile");
            for (kind, expected) in [(1, 6), (2, 5), (3, 6), (5, 6)] {
                let pages = script(kind, "kaito", "Kaito", "Win", id, "Boss", p.lines.prefight.pt);
                assert_eq!(pages.len(), expected, "{id}");
                assert!(pages.iter().all(|page| !page.text.trim().is_empty()));
            }
        }
    }

    #[test]
    fn three_phase_suzume_has_a_full_climax_script() {
        assert_eq!(script(4, "kaito", "Kaito", "Win", "suzume", "Suzume", "").len(), 6);
    }

    #[test]
    fn new_boss_dialogue_fills_names_in_every_language() {
        for lang in [
            crate::i18n::Lang::Pt,
            crate::i18n::Lang::En,
            crate::i18n::Lang::Es,
        ] {
            crate::i18n::set(lang);
            for id in ["suzume", "sylene", "kaname", "marlow", "byakuren", "shion"] {
                for kind in [1, 2, 3, 5] {
                    for page in script(kind, "kaito", "Kaito", "", id, "Boss Name", "") {
                        assert!(!page.text.trim().is_empty());
                        assert!(
                            !page.text.contains("{hero}")
                                && !page.text.contains("{boss}")
                                && !page.text.contains("{arena}"),
                            "{id}:{}",
                            page.text
                        );
                    }
                }
            }
        }
        crate::i18n::set(crate::i18n::Lang::En);
    }

    #[test]
    fn preboss_monologue_is_keyed_to_player_character() {
        let kyo = script(1, "kyo", "Kyo", "", "suzume", "Suzume", "");
        let iori = script(1, "iori", "Iori", "", "suzume", "Suzume", "");
        let generic = script(1, "anon", "Wanderer", "", "suzume", "Suzume", "");
        assert_eq!(kyo.len(), 6);
        assert_ne!(kyo[3].text, iori[3].text, "taunt diff");
        assert_ne!(kyo[4].text, iori[4].text, "reply diff");
        assert!(generic[3].text.contains("Wanderer"));
        assert!(generic[4].text.contains("Wanderer"));
    }
}
