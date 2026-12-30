use super::pick_target;
use super::rank::{rank_key, ranked_hits, Entry};

fn entry<'a>(name: &'a str, id: &'a str, author: &'a str, series: &'a str) -> Entry<'a> {
    Entry {
        name,
        id,
        author,
        series,
    }
}

fn roster<'a>() -> [Entry<'a>; 4] {
    [
        entry("Warusaki", "umf:warusaki", "Someone", "Original"),
        entry("Torbelmo 0009", "umf:torbelmo", "Warusaki3", "Original"),
        entry("Gardun 0040", "umf:gardun", "Another", "Shonen Clash"),
        entry("Kaito", "umf:kaito", "Kong", "Twilight Library Archives"),
    ]
}

fn hits<'a>(entries: &[Entry<'a>], q: &str, category_ok: impl Fn(usize) -> bool) -> Vec<usize> {
    ranked_hits(entries.len(), q, |i| entries[i], category_ok, |_, _| false)
}

#[test]
fn a_query_returns_only_matching_fighters_and_ranks_the_name_first() {
    let entries = roster();
    assert_eq!(hits(&entries, "warusaki", |_| true), vec![0, 1]);
    assert_eq!(hits(&entries, "ZZZZ", |_| true), Vec::<usize>::new());
}

#[test]
fn an_empty_query_returns_every_category_allowed_fighter_in_order() {
    let entries = roster();
    assert_eq!(hits(&entries, "", |_| true), vec![0, 1, 2, 3]);
    assert_eq!(hits(&entries, "   ", |i| i != 2), vec![0, 1, 3]);
    assert_eq!(hits(&entries, "warusaki", |i| i != 0), vec![1]);
}

#[test]
fn profile_words_match_and_every_typed_word_is_required() {
    let entries = roster();
    let with_profile = |q: &str| {
        ranked_hits(
            entries.len(),
            q,
            |i| entries[i],
            |_| true,
            |i, word| i == 3 && word == "fire",
        )
    };
    assert_eq!(with_profile("fire"), vec![3]);
    assert_eq!(with_profile("kaito fire"), vec![3]);
    assert_eq!(with_profile("warusaki fire"), Vec::<usize>::new());
    assert_eq!(hits(&entries, "torbelmo original", |_| true), vec![1]);
}

#[test]
fn name_matches_come_before_author_and_series_matches() {
    let entries = [
        entry("Alpha", "umf:a", "Shonen X", "One"),
        entry("Xshonen", "umf:b", "One", "One"),
        entry("Shonen", "umf:c", "One", "One"),
        entry("Y", "umf:y", "One", "The Shonen Clash"),
    ];
    assert_eq!(hits(&entries, "shonen", |_| true), vec![2, 1, 0, 3]);
    assert_eq!(rank_key(entries[2], "shonen"), 0);
    assert_eq!(rank_key(entries[1], "shonen"), 2);
    assert_eq!(rank_key(entries[0], "shonen"), 3);
    assert_eq!(rank_key(entries[3], "shonen"), 4);
}

#[test]
fn accents_case_and_hyphens_do_not_hide_a_fighter() {
    let entries = [entry("Véspera", "umf:vespera", "Kong", "Kung-Fu Story")];
    assert_eq!(hits(&entries, "VESPERA", |_| true), vec![0]);
    assert_eq!(hits(&entries, "kung fu", |_| true), vec![0]);
}

#[test]
fn a_pick_is_applied_only_when_it_exists_in_the_current_view() {
    assert_eq!(pick_target(&[], 0, &[3, 4]), None);
    assert_eq!(pick_target(&[3, 4], 1, &[3, 4, 5]), Some(4));
    assert_eq!(pick_target(&[3, 4], 5, &[3, 4, 5]), None);
    assert_eq!(pick_target(&[3, 4], 1, &[3]), None);
}
