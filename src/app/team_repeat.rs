use super::App;

fn refuses(picked: &[usize], roster: &[usize], candidate: usize) -> bool {
    picked.contains(&candidate) && roster.iter().any(|i| !picked.contains(i))
}

impl App {
    pub(crate) fn already_on_team(&self, candidate: usize) -> bool {
        let roster: Vec<usize> = self
            .playable()
            .into_iter()
            .filter(|&i| !self.reg.chars[i].broken.get())
            .collect();
        refuses(&self.team_pick, &roster, candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::refuses;

    #[test]
    fn a_fighter_joins_once_while_someone_else_is_free() {
        assert!(refuses(&[1], &[1, 2, 3], 1));
        assert!(!refuses(&[1], &[1, 2, 3], 2));
    }

    #[test]
    fn a_small_roster_can_still_fill_a_big_squad() {
        assert!(!refuses(&[1, 2], &[1, 2], 1));
        assert!(!refuses(&[7], &[7], 7));
    }
}
