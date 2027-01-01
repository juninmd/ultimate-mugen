use super::{compose, due};

const HEROES: [&str; 8] = [
    "kaito", "shion", "akio", "suzume", "bruno", "sylene", "volta", "lian",
];
const FOES: [&str; 6] = ["akio", "shion", "suzume", "bruno", "npc_brute", "oboro"];

#[test]
fn one_word_per_rung_and_never_past_the_ladder() {
    assert!(due(None, 0, 3));
    assert!(due(Some(0), 1, 3));
    assert!(!due(Some(0), 0, 3));
    assert!(!due(None, 3, 3));
    assert!(!due(None, 0, 0));
}

#[test]
fn every_known_hero_answers_every_opponent_by_name() {
    for hero_id in HEROES {
        for foe_id in FOES {
            let boss = foe_id == "oboro";
            let word = compose(hero_id, "Kaito", foe_id, "Akio", boss);
            assert!(
                word.line.contains("Akio"),
                "{hero_id} vs {foe_id}: {}",
                word.line
            );
            assert!(
                word.reply.contains("Kaito"),
                "{hero_id} vs {foe_id}: {}",
                word.reply
            );
            assert!(!word.reply.is_empty());
        }
    }
}

#[test]
fn a_curated_pairing_speaks_to_that_specific_opponent() {
    let pair = compose("kaito", "Kaito", "akio", "Akio", false);
    let other = compose("kaito", "Kaito", "bruno", "Akio", false);
    assert_ne!(pair.line, other.line);
    assert!(pair.line.contains("Akio"));
}

#[test]
fn a_boss_gets_a_crowning_line_and_a_different_reply() {
    let common = compose("kaito", "Kaito", "akio", "Akio", false);
    let boss = compose("kaito", "Kaito", "akio", "Akio", true);
    assert_ne!(common.line, boss.line);
    assert_ne!(common.reply, boss.reply);
    assert_ne!(
        compose("kaito", "Kaito", "oboro", "Oboro", true).line,
        common.line
    );
}

#[test]
fn minions_and_unknown_fighters_get_a_usable_fallback() {
    let minion = compose("mystery", "Hero", "npc_brute", "Brute", false);
    let mugen = compose("umf:kaito", "Kaito", "mystery", "Mystery", false);
    let plain = compose("kaito", "Kaito", "mystery", "Mystery", false);
    assert!(minion.line.contains("Brute") && minion.reply.contains("Hero"));
    assert_ne!(minion.reply, plain.reply);
    assert!(mugen.line.contains("Mystery"));
    assert_eq!(
        compose("kaito", "Kaito", "mystery", "Mystery", false),
        plain
    );
    assert_eq!(
        compose("umf:kaito", "Kaito", "mystery", "Mystery", false),
        plain
    );
}
