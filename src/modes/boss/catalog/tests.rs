use super::*;
use crate::boss::{final_arena, phases, profile, FINAL_BOSSES};

#[test]
fn every_catalog_boss_is_a_real_native_fighter() {
    let lock = include_str!("../../../../fighters.lock.json");
    let lock: serde_json::Value = serde_json::from_str(lock).unwrap();
    let ids: Vec<&str> = lock["fighters"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f["id"].as_str())
        .collect();
    assert_eq!(FINAL_BOSSES.len(), 9);
    for boss in FINAL_BOSSES {
        assert!(
            ids.contains(&boss),
            "boss {boss} is not in fighters.lock.json"
        );
        let profile = profile(boss).expect("profile");
        assert_eq!(profile.id, boss);
        assert!(!profile.short_name.is_empty());
        assert!(profile.epithet.is_complete());
        assert!(profile.mechanic.is_complete());
        assert!(
            profile.phases.len() >= 2,
            "{boss} must awaken at least once"
        );
        assert!(
            profile.phases.len()
                <= if ["oboro", "suzume", "valdric"].contains(&boss) {
                    4
                } else {
                    3
                }
        );
        for phase in profile.phases {
            assert!(phase.name.is_complete());
            assert!(phase.life_mul >= 1.0 && phase.attack_mul >= 0.9 && phase.defence_mul >= 0.9);
            assert!((1..=8).contains(&phase.ai));
        }
        assert!(
            profile.tuning.life > 0.8
                && profile.tuning.attack > 0.8
                && profile.tuning.defence > 0.8
        );
        for line in [
            profile.lines.prefight,
            profile.lines.taunt,
            profile.lines.awakening,
            profile.lines.phase2_goad,
            profile.lines.climax,
            profile.lines.phase3_goad,
            profile.lines.defeat,
            profile.lines.last_words,
            profile.lines.reply,
            profile.lines.ending_a,
            profile.lines.ending_b,
        ] {
            assert!(line.is_complete(), "incomplete line in {boss}");
        }
    }
}

#[test]
fn every_boss_has_a_dedicated_shipped_arena() {
    for (boss, count) in [
        ("oboro", 4),
        ("garan", 3),
        ("valdric", 4),
        ("suzume", 4),
        ("sylene", 3),
        ("kaname", 3),
        ("marlow", 3),
        ("byakuren", 3),
        ("shion", 3),
    ] {
        assert_eq!(phases(boss), count, "{boss}");
        for phase in 1..=count {
            let arena = final_arena(boss, phase);
            assert!(finale::ARENAS.contains(&arena));
            assert!(arena.id.starts_with("finale/"));
        }
    }
    assert_eq!(
        [1, 2, 3].map(|p| final_arena("suzume", p).id),
        [
            "finale/lotus_temple",
            "finale/lotus_crimson",
            "finale/lotus_spectral"
        ]
    );
}

#[test]
fn the_eclipse_boss_climbs_one_arena_per_phase_and_ends_in_the_storm() {
    assert_eq!(
        [
            final_arena("umf:oboro", 1),
            final_arena("oboro", 0),
            final_arena("oboro", 3),
            final_arena("oboro", 9)
        ]
        .map(|a| a.id),
        [
            "finale/eclipse_moon",
            "finale/eclipse_moon",
            "finale/eclipse_void",
            "finale/storm_eye"
        ]
    );
}

#[test]
fn a_trial_waits_for_the_last_phase_of_the_boss_it_belongs_to() {
    for (boss, trial) in [
        ("oboro", Rite::Tempest),
        ("umf:garan", Rite::Caldera),
        ("marlow", Rite::Deck),
        ("valdric", Rite::Throne),
        ("sylene", Rite::Whiteout),
        ("shion", Rite::Moonless),
        ("suzume", Rite::Mirage),
        ("kaname", Rite::Toll),
        ("byakuren", Rite::Bloom),
    ] {
        let last = phases(boss);
        assert_eq!(rite(boss, last), Some(trial), "{boss}");
        let first = last + 1 - rites(boss).len();
        assert!(
            (0..first).all(|phase| rite(boss, phase).is_none()),
            "{boss}"
        );
        assert_eq!(
            (first..=last)
                .filter_map(|phase| rite(boss, phase))
                .collect::<Vec<_>>(),
            rites(boss),
            "{boss}"
        );
        assert_ne!(final_arena(boss, last).id, final_arena(boss, last - 1).id);
    }
    assert_eq!(rite("someone_new", 9), None);
    assert_eq!(rites("umf:valdric"), [Rite::Court, Rite::Throne]);
}
