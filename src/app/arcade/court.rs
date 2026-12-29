use super::App;
use ume_engine::matchs::Rite;

const LIGHT_GUARDS: usize = 4;
const GUARD_LEVEL: i32 = 4;

fn squad(light: usize, heavy: usize) -> Vec<usize> {
    std::iter::repeat_n(light, LIGHT_GUARDS)
        .chain([heavy])
        .collect()
}

fn conscripts(beaten: impl Iterator<Item = usize>) -> Option<(usize, usize)> {
    let mut rivals: Vec<usize> = Vec::new();
    for rival in beaten {
        if !rivals.contains(&rival) {
            rivals.push(rival);
        }
    }
    let light = *rivals.first()?;
    Some((light, rivals.get(1).copied().unwrap_or(light)))
}

impl App {
    pub(crate) fn holds_audience(&self) -> bool {
        self.boss_rite() == Some(Rite::Court)
    }

    pub(crate) fn court_guards(&self) -> Vec<usize> {
        if !self.holds_audience() {
            return Vec::new();
        }
        let named = |id: &str| {
            let ours = |entry: &crate::registry::CharEntry| {
                crate::boss::clean_id(&entry.id) == id && !entry.broken.get()
            };
            self.reg.chars.iter().position(ours)
        };
        let beaten = self
            .arcade
            .iter()
            .flat_map(|run| run.ladder[..run.index].iter().copied());
        let rivals = beaten.filter(|&rival| Some(rival) != self.boss_idx());
        let [light, heavy] = crate::boss::COURT_GUARD;
        let own = named(light).zip(named(heavy));
        let picked = own
            .or_else(|| conscripts(rivals))
            .unwrap_or((self.sel.0, self.sel.0));
        squad(picked.0, picked.1)
    }

    pub(crate) fn partner_level(&self, side: usize, level: i32) -> i32 {
        if side == 1 && self.holds_audience() {
            GUARD_LEVEL
        } else {
            (level - 1).max(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guard_is_two_fighters_at_most_and_the_strongest_closes_it() {
        assert_eq!(squad(3, 8), [3, 3, 3, 3, 8]);
    }

    #[test]
    fn without_guards_of_his_own_the_beaten_rivals_serve_the_throne() {
        assert_eq!(conscripts([5, 5, 7, 9].into_iter()), Some((5, 7)));
        assert_eq!(conscripts([5].into_iter()), Some((5, 5)));
        assert_eq!(conscripts([].into_iter()), None);
    }
}
