use super::{Ally, App, Team};

pub(crate) const ALLY_PICK: u8 = 8;

fn squad(members: &[usize], palettes: &[i32], ally: usize) -> (Vec<usize>, Vec<i32>) {
    let mut palettes: Vec<i32> = palettes
        .iter()
        .copied()
        .chain(std::iter::repeat(1))
        .take(members.len())
        .collect();
    palettes.push(1);
    (members.iter().copied().chain([ally]).collect(), palettes)
}

impl App {
    pub(crate) fn arcade_ally(&self) -> Option<usize> {
        match self.arcade.as_ref()?.ally {
            Ally::Joined(index) => Some(index),
            Ally::Unasked | Ally::Solo => None,
        }
    }

    pub(crate) fn ally_candidates(&self) -> Vec<usize> {
        let boss = self.boss_idx();
        let taken = |i: usize| {
            i == self.sel.0
                || Some(i) == boss
                || self
                    .team
                    .as_ref()
                    .is_some_and(|team| team.members[0].contains(&i))
        };
        (0..self.reg.chars.len())
            .filter(|&i| {
                let entry = &self.reg.chars[i];
                let id = entry.id.trim_start_matches("umf:");
                !taken(i)
                    && !entry.broken.get()
                    && !id.starts_with("npc_")
                    && (!entry.boss || self.boss_progression.is_unlocked(id))
            })
            .collect()
    }

    pub(crate) fn offers_ally(&self) -> bool {
        self.arcade
            .as_ref()
            .is_some_and(|run| run.ally == Ally::Unasked)
            && !self.ally_candidates().is_empty()
    }

    pub(crate) fn answer_ally(&mut self, pick: Option<usize>) {
        let Some(run) = self.arcade.as_mut() else {
            return;
        };
        run.ally = pick.map_or(Ally::Solo, Ally::Joined);
        let Some(ally) = pick else { return };
        let (members, palettes) = match &self.team {
            Some(team) => squad(&team.members[0], &self.team_pal, ally),
            None => squad(&[self.sel.0], &[self.side_pal(0)], ally),
        };
        self.team = Some(Team::new(members, vec![self.sel.1], true));
        self.team_pal = palettes;
    }
}

#[cfg(test)]
mod tests {
    use super::squad;

    #[test]
    fn the_ally_joins_last_so_human_partners_keep_their_slot_and_colors() {
        assert_eq!(squad(&[4], &[3], 9), (vec![4, 9], vec![3, 1]));
        assert_eq!(squad(&[4, 7], &[3, 2], 9), (vec![4, 7, 9], vec![3, 2, 1]));
        assert_eq!(squad(&[4, 7], &[], 9), (vec![4, 7, 9], vec![1, 1, 1]));
    }
}
