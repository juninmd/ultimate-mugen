use super::*;
use crate::i18n::{set, LANGS};

fn memory(how: How) -> Memory {
    Memory {
        hero: "Hero".into(),
        hero_id: "hero".into(),
        place: "Dojo".into(),
        how,
        seconds: 31,
    }
}

#[test]
fn the_winner_gets_a_name_a_scar_and_a_move_and_grows_with_each_win() {
    let mut kept = Rivalries::default();
    assert_eq!(
        kept.beaten_by("npc_brute", "Brute", memory(How::Fair)),
        Rise::Born
    );
    let born = kept.of("npc_brute").unwrap().clone();
    assert_ne!(born.name, "Brute");
    assert!(!born.epithet.is_empty() && born.scars == 1 && born.level == 1 && born.hunting);
    for wanted in [2, 3, 4, 5, 5] {
        assert_eq!(
            kept.beaten_by("npc_brute", "Brute", memory(How::Swift)),
            Rise::Stronger
        );
        let now = kept.of("npc_brute").unwrap();
        assert_eq!(
            (now.level, now.name.as_str(), now.memory.how),
            (wanted, born.name.as_str(), How::Swift)
        );
    }
    assert_eq!(kept.list.len(), 1);
}

#[test]
fn revenge_ends_the_hunt_until_the_rival_wins_again() {
    let mut kept = Rivalries::default();
    kept.beaten_by("rival", "Rival", memory(How::Fair));
    assert_eq!(
        kept.hunter(|_| true).map(|n| n.name.as_str()),
        Some("Rival")
    );
    let fallen = kept.avenged("rival").unwrap();
    assert_eq!((fallen.falls, fallen.scars, fallen.hunting), (1, 2, false));
    assert!(kept.hunter(|_| true).is_none());
    assert_eq!(
        kept.beaten_by("rival", "Rival", memory(How::Hair)),
        Rise::Returned
    );
    assert_eq!(
        kept.of("rival").map(|n| (n.level, n.scars, n.hunting)),
        Some((2, 2, true))
    );
}

#[test]
fn the_ambush_tells_the_real_score() {
    set(crate::i18n::Lang::En);
    let mut kept = Rivalries::default();
    for _ in 0..3 {
        kept.beaten_by("rival", "Rival", memory(How::Fair));
    }
    assert!(lines::ambush(kept.of("rival").unwrap(), "Hero", "hero").starts_with("3 to zero"));
    kept.avenged("rival");
    kept.beaten_by("rival", "Rival", memory(How::Fair));
    assert!(lines::ambush(kept.of("rival").unwrap(), "Hero", "hero").starts_with("4 to 1"));
}

#[test]
fn the_strongest_rival_hunts_first_and_the_list_forgets_the_weakest() {
    let mut kept = Rivalries::default();
    for i in 0..MOST_KEPT + 3 {
        kept.beaten_by(&format!("r{i}"), "R", memory(How::Fair));
        kept.beaten_by("r0", "R", memory(How::Fair));
    }
    assert_eq!(kept.list.len(), MOST_KEPT);
    assert_eq!(kept.hunter(|_| true).map(|n| n.id.as_str()), Some("r0"));
    assert_ne!(
        kept.hunter(|n| n.id != "r0").map(|n| n.id.as_str()),
        Some("r0")
    );
}

#[test]
fn a_fight_is_remembered_by_what_marked_it() {
    assert_eq!(How::told(false, 0.9, 99), How::Clock);
    assert_eq!(How::told(true, 0.1, 9), How::Hair);
    assert_eq!(How::told(true, 0.9, 9), How::Swift);
    assert_eq!(How::told(true, 0.9, 40), How::Untouched);
    assert_eq!(How::told(true, 0.5, 40), How::Fair);
}

#[test]
fn a_damaged_save_starts_clean_and_a_good_one_survives() {
    assert_eq!(Rivalries::parse("not json"), Rivalries::default());
    let mut kept = Rivalries::default();
    kept.beaten_by("rival", "Rival", memory(How::Clock));
    let text = serde_json::to_string(&kept).unwrap();
    assert_eq!(Rivalries::parse(&text), kept);
    let edited = text
        .replace("\"level\":1", "\"level\":255")
        .replace("\"wins\":1", "\"wins\":4294967295");
    let mut edited = Rivalries::parse(&edited);
    assert_eq!(
        edited.beaten_by("rival", "Rival", memory(How::Fair)),
        Rise::Stronger
    );
    assert_eq!(
        edited.of("rival").map(|n| (n.level, n.wins)),
        Some((GRUDGE_LEVELS, u32::MAX))
    );
    let one_broken = text.replacen("[{", "[{\"id\":\"other\",\"scar\":\"tattoo\"},{", 1);
    assert_eq!(Rivalries::parse(&one_broken), kept);
}

#[test]
fn every_line_is_written_in_every_language_without_leftover_marks() {
    let mut kept = Rivalries::default();
    for (lang, _) in LANGS {
        set(lang);
        for how in [How::Clock, How::Swift, How::Untouched, How::Hair, How::Fair] {
            kept.beaten_by("rival", "Rival", memory(how));
            let n = kept.of("rival").unwrap();
            let mut said = vec![
                lines::fall(n),
                lines::ambush(n, "Hero", "hero"),
                lines::ambush(n, "Other", "other"),
                lines::answer(n, "Hero"),
                lines::surrender(n, "Hero"),
                lines::closure(n),
                n.full_name(),
            ];
            said.extend(
                [Rise::Born, Rise::Stronger, Rise::Returned].map(|rise| lines::boast(n, rise)),
            );
            for line in said {
                assert!(!line.trim().is_empty() && !line.contains('{'), "{line}");
            }
        }
    }
}
