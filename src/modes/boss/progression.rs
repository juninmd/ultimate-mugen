use super::catalog::{clean_id, profile, FINAL_BOSSES};

const STORY_REWARD: &str = "byakuren";

#[derive(Clone, Debug, PartialEq)]
pub struct BossToast {
    pub title: String,
    pub subtitle: String,
    pub timer: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossProgression {
    pub clears: usize,
    pub story_clears: usize,
    pub unlocked_oboro: bool,
    pub toast: Option<BossToast>,
}

impl BossProgression {
    pub fn story_reward(roster: &[crate::registry::CharEntry]) -> Option<&str> {
        roster
            .iter()
            .find(|entry| clean_id(&entry.id) == STORY_REWARD)
            .map(|entry| entry.name.as_str())
    }

    fn parse(text: &str) -> Self {
        let mut prog = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "clears" => prog.clears = v.trim().parse().unwrap_or(0),
                "story_clears" => prog.story_clears = v.trim().parse().unwrap_or(0),
                "unlocked_oboro" => prog.unlocked_oboro = v.trim() == "1",
                _ => {}
            }
        }
        if prog.clears > 0 {
            prog.unlocked_oboro = true;
        }
        prog
    }

    fn encode(&self) -> String {
        format!(
            "clears={}\nstory_clears={}\nunlocked_oboro={}\n",
            self.clears,
            self.story_clears,
            if self.unlocked_oboro { 1 } else { 0 }
        )
    }

    pub fn load() -> Self {
        crate::storage::read("boss_save.txt").map_or_else(Self::default, |text| Self::parse(&text))
    }

    pub fn save(&self) {
        crate::storage::write("boss_save.txt", &self.encode());
    }

    pub fn is_unlocked(&self, id: &str) -> bool {
        let clean = clean_id(id);
        if clean.starts_with("npc_") {
            false
        } else if clean == "oboro" {
            self.unlocked_oboro || self.clears > 0
        } else if clean == STORY_REWARD {
            self.story_clears > 0
        } else {
            true
        }
    }

    pub fn is_final_gauntlet(&self) -> bool {
        self.clears % super::saga::SAGA_STEPS == FINAL_BOSSES.len()
    }

    pub fn current_boss_id(&self, player_id: &str) -> &'static str {
        let clean = clean_id(player_id);
        let step = self.clears % super::saga::SAGA_STEPS;
        if step == FINAL_BOSSES.len() {
            return super::saga::final_summit_boss(clean);
        }
        let boss = FINAL_BOSSES[step];
        if boss == clean {
            FINAL_BOSSES[(step + 1) % FINAL_BOSSES.len()]
        } else {
            boss
        }
    }

    pub fn boss_stage(boss_id: &str) -> &'static str {
        super::catalog::boss_stage(boss_id)
    }

    pub fn on_clear(&mut self, player_id: &str, defeated_boss: &str) -> Option<BossToast> {
        let clean_boss = clean_id(defeated_boss);
        let was_locked = !self.is_unlocked("oboro");
        if clean_boss == "oboro" || was_locked {
            self.unlocked_oboro = true;
        }
        self.clears += 1;
        self.save();
        let next_id = self.current_boss_id(player_id);
        let next_name = profile(next_id).map_or("OBORO", |p| p.short_name);
        let toast = if was_locked {
            Some(BossToast {
                title: crate::i18n::t("boss.unlocked_oboro").to_string(),
                subtitle: crate::i18n::tf("boss.next_villain", &[("{boss}", next_name)]),
                timer: 5.0,
            })
        } else {
            Some(BossToast {
                title: crate::i18n::t("boss.cleared").to_string(),
                subtitle: crate::i18n::tf("boss.next_villain", &[("{boss}", next_name)]),
                timer: 4.0,
            })
        };
        self.toast = toast.clone();
        toast
    }

    pub fn on_story_clear(&mut self, reward: Option<&str>) -> Option<BossToast> {
        let first = self.story_clears == 0;
        self.story_clears += 1;
        self.save();
        let toast = if let Some(name) = reward.filter(|_| first).map(str::to_uppercase) {
            Some(BossToast {
                title: match crate::i18n::get() {
                    crate::i18n::Lang::Pt => format!("★ {name} DESBLOQUEADO! ★"),
                    crate::i18n::Lang::En => format!("★ {name} UNLOCKED! ★"),
                    crate::i18n::Lang::Es => format!("★ ¡{name} DESBLOQUEADO! ★"),
                },
                subtitle: crate::i18n::tr3(
                    "Recompensa por zerar o Modo História!",
                    "Story Mode completion reward!",
                    "¡Recompensa por completar el Modo Historia!",
                )
                .to_string(),
                timer: 5.5,
            })
        } else {
            None
        };
        if toast.is_some() {
            self.toast = toast.clone();
        }
        toast
    }

    pub fn tick_toast(&mut self, dt: f32) {
        if let Some(t) = self.toast.as_mut() {
            t.timer -= dt;
            if t.timer <= 0.0 {
                self.toast = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_progression_rotates_all_bosses_and_unlocks_oboro() {
        let mut prog = BossProgression::default();
        assert_eq!(prog.clears, 0);
        assert!(!prog.is_unlocked("oboro"));
        assert_eq!(prog.current_boss_id("kaito"), "oboro");
        assert_eq!(prog.current_boss_id("oboro"), "garan");
        let toast1 = prog.on_clear("kaito", "oboro");
        assert!(prog.is_unlocked("oboro"));
        assert_eq!(prog.clears, 1);
        assert_eq!(prog.current_boss_id("kaito"), "garan");
        assert!(toast1.is_some());
        assert_eq!(prog.current_boss_id("garan"), "valdric");
        prog.on_clear("kaito", "garan");
        assert_eq!(prog.clears, 2);
        assert_eq!(prog.current_boss_id("kaito"), "valdric");
        prog.on_clear("kaito", "valdric");
        assert_eq!(prog.clears, 3);
        assert_eq!(prog.current_boss_id("kaito"), "suzume");
        for id in FINAL_BOSSES {
            assert_ne!(
                prog.current_boss_id(id),
                id,
                "anti-mirror never picks the player as boss"
            );
        }
    }

    #[test]
    fn every_boss_appears_in_the_rotation_across_clears() {
        let mut seen = std::collections::BTreeSet::new();
        for clears in 0..FINAL_BOSSES.len() * 2 {
            let mut prog = BossProgression {
                clears,
                unlocked_oboro: true,
                ..Default::default()
            };
            let id = prog.current_boss_id("kaito");
            seen.insert(id);
            let toast = prog.on_clear("kaito", id).expect("toast");
            assert!(!toast.subtitle.is_empty());
        }
        assert_eq!(seen.len(), FINAL_BOSSES.len());
    }

    #[test]
    fn the_player_can_choose_every_villain_but_never_a_street_thug() {
        assert!(FINAL_BOSSES
            .iter()
            .all(|id| super::super::is_final_boss(id, false)));
        assert!(super::super::is_final_boss("imported_tyrant", true));
        assert!(!super::super::is_final_boss("npc_brute", true));
        assert!(!super::super::is_final_boss("kaito", false));
    }

    #[test]
    fn the_save_format_stays_compatible_with_old_files() {
        let old = BossProgression::parse("clears=2\nstory_clears=1\nunlocked_oboro=0\n");
        assert_eq!(
            (old.clears, old.story_clears, old.unlocked_oboro),
            (2, 1, true)
        );
        let empty = BossProgression::default();
        assert_eq!(BossProgression::parse(&empty.encode()), empty);
    }

    #[test]
    fn only_catalog_bosses_define_their_phase_count() {
        assert_eq!(
            [
                "umf:oboro",
                "oboro",
                "umf:garan",
                "valdric",
                "suzume",
                "sylene",
                "shion",
                "kaname",
                "byakuren"
            ]
            .map(super::super::phases),
            [4, 4, 3, 4, 4, 3, 3, 3, 3]
        );
    }
}
