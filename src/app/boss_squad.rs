use ume_engine::matchs::BOSS_SQUAD_MAX;

pub(crate) const BOSS_SQUADS: [usize; 6] = [1, 3, 5, 10, 15, 20];

#[derive(Clone, Copy, Debug)]
pub struct BossCfg {
    pub squad: usize,
    pub own: Option<usize>,
    pub daily: bool,
}

impl Default for BossCfg {
    fn default() -> Self {
        BossCfg {
            squad: 5,
            own: None,
            daily: true,
        }
    }
}

impl BossCfg {
    pub fn picks(&self) -> usize {
        let squad = self.squad.clamp(1, squad_cap());
        self.own.map_or(squad, |n| n.clamp(1, squad))
    }

    pub fn choose_picks(&mut self, n: usize) {
        self.own = (n < self.squad).then_some(n);
    }
}

pub(crate) fn pick_choices(squad: usize) -> Vec<usize> {
    BOSS_SQUADS
        .iter()
        .copied()
        .filter(|&n| n < squad)
        .chain([squad])
        .collect()
}

pub(crate) const fn squad_cap() -> usize {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        10
    } else {
        BOSS_SQUAD_MAX
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_picks_the_whole_squad_unless_they_ask_for_cpu_allies() {
        let mut cfg = BossCfg {
            squad: 10,
            ..Default::default()
        };
        assert_eq!(cfg.picks(), 10, "no CPU ally joins by default");
        cfg.choose_picks(3);
        assert_eq!(cfg.picks(), 3);
        cfg.squad = 1;
        assert_eq!(
            cfg.picks(),
            1,
            "a smaller squad never asks for more picks than it holds"
        );
        cfg.squad = 10;
        cfg.choose_picks(10);
        cfg.squad = 5;
        assert_eq!(
            cfg.picks(),
            5,
            "picking everyone survives a squad size change"
        );
    }

    #[test]
    fn every_squad_size_offers_picking_everyone_last() {
        assert_eq!(pick_choices(1), vec![1]);
        assert_eq!(pick_choices(20), vec![1, 3, 5, 10, 15, 20]);
        assert!(BOSS_SQUADS
            .iter()
            .all(|&n| pick_choices(n).last() == Some(&n)));
    }

    #[test]
    fn squads_reach_twenty_fighters_on_desktop() {
        assert_eq!(*BOSS_SQUADS.last().unwrap(), 20);
        assert!(squad_cap() >= 10);
    }
}
