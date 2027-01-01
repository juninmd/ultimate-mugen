use super::{compose, due};

#[test]
fn defeat_word_due_only_once_per_rung() {
    assert!(due(None, 0, 4));
    assert!(!due(Some(0), 0, 4));
    assert!(due(Some(0), 1, 4));
    assert!(!due(None, 4, 4));
}

#[test]
fn defeat_word_special_pair_is_symmetric() {
    let a = compose("kaito", "Kaito", "akio", "Akio", false);
    let b = compose("akio", "Akio", "kaito", "Kaito", false);
    assert!(a.line.contains("Akio"));
    assert!(a.reply.contains("Kaito"));
    assert!(b.line.contains("Kaito"));
    assert!(b.reply.contains("Akio"));
    assert_ne!(a.line, b.line);
}

#[test]
fn defeat_word_uses_boss_line_and_reply() {
    let word = compose("bruno", "Bruno", "oboro", "Oboro", true);
    assert!(word.line.contains("Oboro"));
    assert!(word.reply.contains("Bruno"));
    let normal = compose("bruno", "Bruno", "oboro", "Oboro", false);
    assert_ne!(word.line, normal.line);
}

#[test]
fn defeat_word_minion_gets_impersonal_reply() {
    let word = compose("lian", "Lian", "npc_boss_a", "Guard", false);
    assert!(word.line.contains("Guard"));
    assert!(word.reply.contains("Lian"));
    let lower = word.reply.to_lowercase();
    assert!(
        lower.contains("personal") || lower.contains("pessoal"),
        "minion reply should feel impersonal: {}",
        word.reply
    );
}

#[test]
fn defeat_word_named_hero_fallback_mentions_rematch() {
    let word = compose("kaito", "Kaito", "random_foe", "Rival", false);
    assert!(word.line.contains("Rival"));
    assert!(word.reply.contains("Kaito"));
}
