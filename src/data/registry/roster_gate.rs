use super::*;

fn bundled(entry: &CharEntry) -> bool {
    !entry.mugen
        && entry
            .id
            .strip_prefix("umf:")
            .is_some_and(|id| BUILTIN.iter().any(|(builtin, _)| *builtin == id))
}

impl Registry {
    pub fn set_mugen_only(&mut self, on: bool) -> bool {
        if on == !self.hidden.is_empty() {
            return false;
        }
        if on {
            if self.chars.iter().all(bundled) {
                return false;
            }
            (self.hidden, self.chars) = std::mem::take(&mut self.chars)
                .into_iter()
                .partition(bundled);
            for entry in &self.hidden {
                entry.unload();
            }
            return !self.hidden.is_empty();
        }
        let shown: std::collections::HashSet<String> =
            self.chars.iter().map(|entry| entry.id.clone()).collect();
        let mut roster = std::mem::take(&mut self.hidden);
        roster.retain(|entry| !shown.contains(&entry.id));
        roster.append(&mut self.chars);
        self.chars = roster;
        true
    }

    pub fn has_bundled_fighters(&self) -> bool {
        !self.hidden.is_empty() || self.chars.iter().any(bundled)
    }

    pub fn only_mugen_fighters(&self) -> bool {
        self.chars.iter().all(|entry| entry.mugen)
    }

    pub fn showcase(&self, i: usize) -> bool {
        let entry = &self.chars[i];
        !entry.mugen || (entry.id.starts_with("mugen:bundled:") && self.only_mugen_fighters())
    }

    pub fn stand_in(&self, id: &str, avoid: usize) -> Option<usize> {
        let usable = |i: &usize| !self.chars[*i].broken.get();
        let mut pool: Vec<usize> = (0..self.chars.len())
            .filter(|i| *i != avoid)
            .filter(usable)
            .collect();
        if pool.is_empty() {
            pool.extend((0..self.chars.len()).filter(usable));
        }
        let kinds = if id.starts_with("npc_") {
            pool.len().min(STAND_IN_KINDS)
        } else {
            pool.len()
        };
        let hash = id.bytes().fold(0x811c_9dc5u32, |hash, byte| {
            (hash ^ byte as u32).wrapping_mul(0x0100_0193)
        });
        (kinds > 0).then(|| pool[hash as usize % kinds])
    }
}

const STAND_IN_KINDS: usize = if cfg!(target_arch = "wasm32") { 2 } else { 4 };

#[cfg(test)]
mod tests {
    use super::*;

    fn mixed() -> Registry {
        let mut registry = Registry::new();
        registry.add_bundled_mugen();
        registry
    }

    #[cfg(fighters)]
    #[test]
    fn mugen_only_hides_every_bundled_fighter_and_gives_them_back_in_order() {
        let mut registry = mixed();
        let ids = |registry: &Registry| {
            registry
                .chars
                .iter()
                .map(|entry| entry.id.clone())
                .collect::<Vec<_>>()
        };
        let before = ids(&registry);
        assert!(registry.set_mugen_only(true));
        assert!(!registry.chars.is_empty() && registry.only_mugen_fighters());
        assert!(!registry.set_mugen_only(true));
        assert!(registry.set_mugen_only(false));
        assert_eq!(ids(&registry), before);
    }

    #[cfg(fighters)]
    #[test]
    fn a_fighter_pack_the_player_imports_stays_visible_in_mugen_only() {
        let mut registry = mixed();
        registry.set_mugen_only(true);
        registry.add_native_json(BUILTIN[0].1).unwrap();
        let id = format!("umf:{}", BUILTIN[0].0);
        assert!(registry.chars.iter().any(|entry| entry.id == id));
        registry.set_mugen_only(false);
        assert_eq!(
            registry.chars.iter().filter(|entry| entry.id == id).count(),
            1
        );
    }

    #[cfg(fighters)]
    #[test]
    fn the_roster_is_never_emptied() {
        let mut registry = Registry::new();
        assert!(!registry.set_mugen_only(true));
        assert!(!registry.chars.is_empty());
    }

    #[test]
    fn stand_ins_are_stable_and_avoid_the_player() {
        let mut registry = mixed();
        registry.set_mugen_only(true);
        for id in ["oboro", "garan", "npc_brute", "npc_phantom"] {
            let pick = registry.stand_in(id, 0).unwrap();
            assert_ne!(pick, 0);
            assert_eq!(registry.stand_in(id, 0), Some(pick));
        }
        registry.chars.truncate(1);
        assert_eq!(registry.stand_in("oboro", 0), Some(0));
    }
}
