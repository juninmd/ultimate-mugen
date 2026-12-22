use super::*;

const LANGS: [&str; 3] = ["en", "pt", "es"];
const BIO_MAX_CHARS: usize = 260;

pub(super) fn original_ids() -> Vec<String> {
    let guest = |json: &str| serde_json::from_str::<serde_json::Value>(json).unwrap().get("extends").is_some();
    crate::registry::BUILTIN.iter().filter(|(_, json)| !guest(json)).map(|(id, _)| id.to_string()).collect()
}

pub(super) fn built_in(id: &str) -> CharProfile {
    let (_, json) = crate::registry::BUILTIN.iter().find(|(name, _)| *name == id).expect("built-in fighter");
    let raw: serde_json::Value = serde_json::from_str(json).unwrap();
    let profile = raw.get("profile").unwrap_or_else(|| panic!("{id} has no profile")).clone();
    serde_json::from_value(profile).unwrap()
}

#[test]
fn every_built_in_fighter_has_a_full_profile_in_every_language() {
    for id in original_ids() {
        let profile = built_in(&id);
        for lang in LANGS {
            let nationality = profile
                .nationality
                .0
                .get(lang)
                .map(String::as_str)
                .unwrap_or("");
            let bio = profile.bio.0.get(lang).map(String::as_str).unwrap_or("");
            assert!(!nationality.trim().is_empty(), "{id} nationality {lang}");
            assert!(!bio.trim().is_empty(), "{id} bio {lang}");
            assert!(
                bio.chars().count() <= BIO_MAX_CHARS,
                "{id} bio {lang} is too long"
            );
        }
    }
}

#[test]
fn wrap_breaks_on_words_and_keeps_every_word() {
    let lines = wrap("one two three four five", 9.0, |s| s.chars().count() as f32);
    assert_eq!(lines, ["one two", "three", "four five"]);
}

#[test]
fn wrap_keeps_a_word_longer_than_the_line() {
    let lines = wrap("abcdefghijkl mn", 5.0, |s| s.chars().count() as f32);
    assert_eq!(lines, ["abcdefghijkl", "mn"]);
}

#[test]
fn profile_query_matches_alignment_element_weakness_and_country() {
    let p: CharProfile = serde_json::from_str(
        r#"{"country":"jp","element":"fire","weakness":"water","alignment":"villain","origin":{"en":"Kyoto"},"tags":["rushdown"]}"#,
    )
    .unwrap();
    assert!(matches_query(&p, "fire"));
    assert!(matches_query(&p, "water"));
    assert!(matches_query(&p, "villain"));
    assert!(matches_query(&p, "kyoto"));
    assert!(matches_query(&p, "rushdown"));
    assert!(!matches_query(&p, "ice"));
    assert!(alignment_label("hero").is_some());
    assert!(alignment_label("anti-hero").is_some());
    assert!(alignment_label("unknown").is_none());
}
