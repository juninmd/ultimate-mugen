use super::text::LocalText;

#[derive(Clone, Copy, Debug)]
pub struct RivalEncounter {
    pub rival: &'static str,
    pub stage: &'static str,
    pub taunt: LocalText,
    pub reply: LocalText,
}

#[derive(Clone, Copy, Debug)]
pub struct ArcadeStory {
    pub hero: &'static str,
    pub title: LocalText,
    pub nemesis: &'static str,
    pub rivals: &'static [RivalEncounter],
}

const fn enc(
    rival: &'static str,
    stage: &'static str,
    taunt: LocalText,
    reply: LocalText,
) -> RivalEncounter {
    RivalEncounter {
        rival,
        stage,
        taunt,
        reply,
    }
}

mod roster_a;
mod roster_b;

fn all() -> impl Iterator<Item = &'static ArcadeStory> {
    roster_a::STORIES.iter().chain(roster_b::STORIES.iter())
}

pub fn story_for(hero_id: &str) -> Option<&'static ArcadeStory> {
    let id = super::clean_id(hero_id);
    all().find(|story| story.hero == id)
}

pub fn encounters(hero_id: &str) -> &'static [RivalEncounter] {
    story_for(hero_id).map_or(&[], |story| story.rivals)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::FINAL_BOSSES;

    #[test]
    fn every_native_hero_has_a_valid_story_route() {
        let lock: serde_json::Value =
            serde_json::from_str(include_str!("../../../fighters.lock.json")).unwrap();
        let ids: Vec<&str> = lock["fighters"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f["id"].as_str())
            .collect();
        let stages: Vec<String> = crate::stages::builtin().into_iter().map(|s| s.id).collect();
        let mut heroes = std::collections::BTreeSet::new();
        for story in all() {
            assert!(ids.contains(&story.hero), "unknown hero {}", story.hero);
            assert!(
                heroes.insert(story.hero),
                "duplicate story for {}",
                story.hero
            );
            assert!(story.title.is_complete());
            assert!(
                FINAL_BOSSES.contains(&story.nemesis),
                "{} has invalid nemesis {}",
                story.hero,
                story.nemesis
            );
            assert_eq!(story.rivals.len(), 2, "{}", story.hero);
            for encounter in story.rivals {
                assert!(
                    ids.contains(&encounter.rival),
                    "unknown rival {}",
                    encounter.rival
                );
                assert_ne!(encounter.rival, story.hero, "hero fights itself");
                assert!(!encounter.rival.starts_with("npc_"));
                assert!(
                    stages.iter().any(|stage| stage == encounter.stage),
                    "{} uses missing stage {}",
                    story.hero,
                    encounter.stage
                );
                assert!(encounter.taunt.is_complete() && encounter.reply.is_complete());
            }
        }
        for id in [
            "kaito", "shion", "akio", "suzume", "bruno", "sylene", "volta", "lian", "garan",
            "marlow", "kaname", "jin", "daichi", "valdric", "haruki", "byakuren", "oboro",
        ] {
            assert!(story_for(id).is_some(), "missing story for {id}");
        }
        assert_eq!(heroes.len(), 17);
    }

    #[test]
    fn rival_lines_are_available_in_every_language() {
        for story in all() {
            for encounter in story.rivals {
                for line in [encounter.taunt, encounter.reply] {
                    assert!(!line.pt.trim().is_empty());
                    assert!(!line.en.trim().is_empty());
                    assert!(!line.es.trim().is_empty());
                }
            }
        }
    }
}
