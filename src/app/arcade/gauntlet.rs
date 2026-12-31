use super::App;
use crate::boss::saga;
use crate::registry::CharEntry;

fn villain_indices(
    entries: &[(&str, bool, bool)],
    me: usize,
    mate: Option<usize>,
    summit: usize,
) -> Vec<usize> {
    let player_id = entries.get(me).map_or("", |e| e.0);
    let mate_id = mate.and_then(|i| entries.get(i)).map(|e| e.0);
    let mut ladder = Vec::new();
    for villain in saga::gauntlet_order(player_id, mate_id) {
        if let Some(index) = entries
            .iter()
            .enumerate()
            .position(|(i, &(id, _, broken))| {
                i != me
                    && Some(i) != mate
                    && i != summit
                    && !broken
                    && crate::boss::clean_id(id) == villain
            })
        {
            ladder.push(index);
        }
    }
    for (i, &(id, boss, broken)) in entries.iter().enumerate() {
        if i != me
            && Some(i) != mate
            && i != summit
            && !broken
            && !ladder.contains(&i)
            && crate::boss::is_final_boss(id, boss)
        {
            ladder.push(i);
        }
    }
    ladder
}

pub(super) fn villain_ladder(
    chars: &[CharEntry],
    me: usize,
    mate: Option<usize>,
    summit: usize,
) -> Vec<usize> {
    let entries: Vec<(&str, bool, bool)> = chars
        .iter()
        .map(|c| (c.id.as_str(), c.boss, c.broken.get()))
        .collect();
    villain_indices(&entries, me, mate, summit)
}

impl App {
    pub(crate) fn arcade_gauntlet(&mut self, me: usize, mate: Option<usize>) {
        let summit_id = saga::final_summit_boss(&self.player_char_id());
        let summit = (0..self.reg.chars.len())
            .find(|&i| {
                i != me
                    && Some(i) != mate
                    && !self.reg.chars[i].broken.get()
                    && crate::boss::clean_id(&self.reg.chars[i].id) == summit_id
            })
            .or_else(|| self.final_bosses(me, mate).into_iter().next());
        self.arcade_climb_inner(me, mate, summit, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::FINAL_BOSSES;

    #[test]
    fn final_gauntlet_ladder_contains_only_villains_in_sanctuary_order() {
        let mut entries: Vec<(&str, bool, bool)> = vec![
            ("umf:kaito", false, false),
            ("umf:akio", false, false),
            ("umf:bruno", false, false),
        ];
        for id in FINAL_BOSSES {
            entries.push((id, true, false));
        }
        let oboro = entries.iter().position(|e| e.0 == "oboro").unwrap();
        let ladder = villain_indices(&entries, 0, None, oboro);
        let ids: Vec<&str> = ladder.iter().map(|&i| entries[i].0).collect();
        assert_eq!(ids, saga::SANCTUARY_WARDENS);
        assert!(ladder.iter().all(|&i| entries[i].1));
        assert!(!ladder.contains(&0) && !ladder.contains(&1) && !ladder.contains(&2));
    }
}
