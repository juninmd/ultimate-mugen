pub mod lines;
pub mod reaction;
pub mod store;
pub mod vendetta;

pub use store::{Bond, Record, RivalryLog};

pub fn record_for(hero: &str, rival: &str) -> Record {
    store::record_for(hero, rival)
}

pub fn note_pre(hero: &str, rival: &str) -> Record {
    store::note_pre(hero, rival)
}

pub fn note_outcome(hero: &str, rival: &str, hero_won: bool) -> Record {
    store::note_outcome(hero, rival, hero_won)
}

pub fn set_bond(hero: &str, rival: &str, bond: Bond) -> Record {
    store::set_bond(hero, rival, bond)
}

pub fn mark_debt(hero: &str, rival: &str) -> Record {
    store::mark_debt(hero, rival)
}

pub fn clear_debt_grant_vow(hero: &str, rival: &str) -> Record {
    store::clear_debt_grant_vow(hero, rival)
}

pub fn debt_for(hero: &str, rival: &str) -> u8 {
    store::debt_for(hero, rival)
}

pub fn vow_for(hero: &str, rival: &str) -> u8 {
    store::vow_for(hero, rival)
}

pub fn any_debt_for(hero: &str) -> Option<Record> {
    store::any_debt_for(hero)
}

pub fn affinity_for(hero: &str, rival: &str) -> i16 {
    store::affinity_for(hero, rival)
}

pub fn ending_line(hero_id: &str, hero_name: &str) -> Option<String> {
    let record = store::ending_record(hero_id)?;
    let rival_id = record.rival.clone();
    let rival_name = rival_id
        .split(|c| c == '_' || c == '-')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let rival_name = if rival_name.is_empty() {
        rival_id
    } else {
        rival_name
    };
    let base = reaction::ending_line(&record, hero_name, &rival_name);
    let extra = if record.debt > 0 {
        Some(vendetta::consequence_line(
            &record,
            false,
            hero_name,
            &rival_name,
        ))
    } else if record.vow > 0 {
        Some(vendetta::vow_line(hero_name, &rival_name))
    } else {
        None
    };
    Some(match extra {
        Some(tail) => format!("{base} {tail}"),
        None => base,
    })
}

#[cfg(test)]
mod tests {
    use super::lines;
    use super::reaction;
    use super::store::{Bond, Record, RivalryLog};
    use super::vendetta;

    fn rec(meetings: u8, wins: u8, losses: u8, bond: Bond) -> Record {
        Record {
            hero: "kaito".into(),
            rival: "akio".into(),
            meetings,
            wins,
            losses,
            bond,
            debt: 0,
            vow: 0,
        }
    }

    #[test]
    fn pre_fight_lines_change_with_history() {
        let first = lines::pre_taunt(&rec(0, 0, 0, Bond::Neutral), "Kaito", "Akio");
        let rematch = lines::pre_taunt(&rec(1, 1, 0, Bond::Neutral), "Kaito", "Akio");
        let respect = lines::pre_taunt(&rec(2, 0, 1, Bond::Respect), "Kaito", "Akio");
        let grudge = lines::pre_taunt(&rec(2, 1, 1, Bond::Grudge), "Kaito", "Akio");
        assert_ne!(first, rematch);
        assert_ne!(rematch, respect);
        assert_ne!(respect, grudge);
        assert!(first.contains("Akio") || first.contains("Kaito"));
    }

    #[test]
    fn post_fight_reaction_changes_with_outcome() {
        let win = reaction::post_reaction(&rec(1, 1, 0, Bond::Respect), true, "Kaito", "Akio");
        let loss = reaction::post_reaction(&rec(1, 0, 1, Bond::Respect), false, "Kaito", "Akio");
        assert_ne!(win, loss);
    }

    #[test]
    fn ending_line_reflects_bond() {
        let respect = reaction::ending_line(&rec(2, 2, 0, Bond::Respect), "Kaito", "Akio");
        let grudge = reaction::ending_line(&rec(2, 0, 2, Bond::Grudge), "Kaito", "Akio");
        let neutral = reaction::ending_line(&rec(1, 1, 0, Bond::Neutral), "Kaito", "Akio");
        assert_ne!(respect, grudge);
        assert_ne!(grudge, neutral);
    }

    #[test]
    fn log_tracks_meetings_outcomes_and_bond() {
        let mut log = RivalryLog::default();
        let first = log.note_pre("kaito", "akio");
        assert_eq!(first.meetings, 0);
        let after = log.note_outcome("kaito", "akio", true);
        assert_eq!(after.wins, 1);
        let bond = log.set_bond("kaito", "akio", Bond::Respect);
        assert_eq!(bond.bond, Bond::Respect);
        let got = log.get("kaito", "akio");
        assert_eq!(got.meetings, 1);
        assert_eq!(got.wins, 1);
        assert_eq!(got.bond, Bond::Respect);
    }

    #[test]
    fn parse_tolerates_bad_data() {
        let parsed = RivalryLog::parse("not json");
        assert!(parsed.list.is_empty());
        let parsed = RivalryLog::parse(
            r#"{"list":[{"hero":"k","rival":"a","meetings":2,"wins":1,"losses":0,"bond":"grudge"}]}"#,
        );
        assert_eq!(parsed.list.len(), 1);
        assert_eq!(parsed.list[0].bond, Bond::Grudge);
    }

    #[test]
    fn debt_and_vow_are_tracked() {
        let mut log = RivalryLog::default();
        log.note_outcome("kaito", "akio", false);
        let i = log.list.iter().position(|r| r.hero == "kaito").unwrap();
        log.list[i].debt = 1;
        assert_eq!(log.get("kaito", "akio").debt, 1);
        log.list[i].debt = 0;
        log.list[i].vow = 1;
        assert_eq!(log.get("kaito", "akio").vow, 1);
    }

    #[test]
    fn debt_clears_into_vow_and_changes_affinity() {
        let mut log = RivalryLog::default();
        let after_loss = log.mark_debt("hero", "rival");
        assert_eq!(after_loss.debt, 1);
        assert!(log.any_debt_for("hero").is_some());
        let after_win = log.clear_debt_grant_vow("hero", "rival");
        assert_eq!(after_win.debt, 0);
        assert_eq!(after_win.vow, 1);
        assert!(log.any_debt_for("hero").is_none());
        assert!(super::store::affinity(&after_win) > super::store::affinity(&after_loss));
        let end = format!(
            "{} {}",
            reaction::ending_line(&after_win, "Hero", "Rival"),
            vendetta::vow_line("Hero", "Rival")
        );
        assert!(end.contains("Rival"));
    }

    #[test]
    fn vendetta_lines_mention_rival() {
        let rec = Record {
            hero: "k".into(),
            rival: "a".into(),
            meetings: 1,
            wins: 0,
            losses: 1,
            bond: Bond::Grudge,
            debt: 1,
            vow: 0,
        };
        let line = vendetta::consequence_line(&rec, false, "Kaito", "Akio");
        assert!(line.contains("Akio"));
    }
}
