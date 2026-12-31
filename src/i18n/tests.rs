use super::*;

#[test]
fn catalogs_are_complete_in_both_languages() {
    assert!(
        keys_without_english().is_empty(),
        "every Portuguese key needs an English entry: {:?}",
        keys_without_english()
    );
    for (k, _) in EN {
        assert!(
            PT.iter().any(|(p, _)| p == k),
            "missing pt-BR entry for {k}"
        );
    }
}

#[test]
fn lookup_falls_back_to_english_then_to_the_key() {
    set(Lang::Pt);
    assert_eq!(t("menu.survival"), "Sobrevivência");
    assert_eq!(t("menu.nonexistent.key"), "menu.nonexistent.key");
    assert!(missing_logged().contains(&"menu.nonexistent.key"));
    set(Lang::En);
    assert_eq!(t("menu.survival"), "Survival");
}

#[test]
fn missing_keys_are_logged_only_once() {
    set(Lang::En);
    let _ = t("another.missing.key");
    let _ = t("another.missing.key");
    assert_eq!(
        missing_logged()
            .iter()
            .filter(|key| **key == "another.missing.key")
            .count(),
        1
    );
}

#[test]
fn english_is_the_default_locale() {
    assert_eq!(default_lang(), Lang::En);
}

#[test]
fn spanish_catalog_covers_every_key() {
    for (k, _) in EN {
        assert!(ES.iter().any(|(e, _)| e == k), "missing es entry for {k}");
    }
}

#[test]
fn language_codes_round_trip() {
    for (l, _) in LANGS {
        assert_eq!(Lang::from_code(l.code()), l);
    }
    assert_eq!(Lang::En.next(1), Lang::Pt);
    assert_eq!(Lang::En.next(-1), Lang::Es);
}

#[test]
fn spanish_inline_translation_falls_back_to_english() {
    set(Lang::Es);
    assert_eq!(tr("Voltar", "Back"), "Volver");
    assert_eq!(tr("x", "Unmapped text"), "Unmapped text");
    assert_eq!(tr3("a", "b", "c"), "c");
    set(Lang::En);
}

#[test]
fn fill_replaces_named_slots() {
    assert_eq!(fill("{a} and {b}", &[("a", "1"), ("b", "2")]), "1 and 2");
}

#[test]
fn system_locale_codes_map_to_supported_languages() {
    assert_eq!(system::from_code("pt-BR"), Lang::Pt);
    assert_eq!(system::from_code("es_MX.UTF-8"), Lang::Es);
    assert_eq!(system::from_code("de-DE"), Lang::En);
    assert_eq!(system::from_code(""), Lang::En);
}
