use super::boss_squad::squad_cap;
use ume_engine::matchs::SWARM_MAX_TOTAL;

const SQUADS: [usize; 7] = [1, 2, 3, 4, 5, 10, 20];
pub(crate) const FOE_TOTALS: [usize; 6] = [1, 5, 10, 25, 50, 100];
const AT_ONCE: [usize; 4] = [12, 25, 50, 100];
const MIN_POOL: usize = 3;
pub(crate) const AUTO: usize = 0;

pub(crate) fn active_cap() -> usize {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        12
    } else if touch_browser() {
        25
    } else {
        100
    }
}

#[cfg(target_arch = "wasm32")]
fn touch_browser() -> bool {
    crate::web_input::is_touch()
}

#[cfg(not(target_arch = "wasm32"))]
fn touch_browser() -> bool {
    false
}

pub(crate) const fn distinct_budget() -> usize {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        10
    } else if cfg!(target_arch = "wasm32") {
        16
    } else {
        24
    }
}

pub(crate) const fn pool_cap(squad: usize) -> usize {
    let left = distinct_budget().saturating_sub(squad);
    if left > MIN_POOL {
        left
    } else {
        MIN_POOL
    }
}

pub(crate) fn squads() -> Vec<usize> {
    SQUADS.into_iter().filter(|&n| n <= squad_cap()).collect()
}

pub(crate) fn at_once_choices(total: usize) -> Vec<usize> {
    let mut sizes = vec![AUTO];
    sizes.extend(AT_ONCE.into_iter().filter(|&n| n <= total));
    sizes
}

#[derive(Clone, Copy, Debug)]
pub struct ArenaCfg {
    pub squad: usize,
    pub total: usize,
    pub at_once: usize,
    pub random: bool,
    pub foe: usize,
    pub ring_out: bool,
    pub teams: usize,
}

impl Default for ArenaCfg {
    fn default() -> Self {
        ArenaCfg {
            squad: 1,
            total: 1,
            at_once: AUTO,
            random: true,
            foe: 0,
            ring_out: false,
            teams: 2,
        }
    }
}

impl ArenaCfg {
    pub fn slots(&self) -> usize {
        let wanted = if self.at_once == AUTO {
            active_cap()
        } else {
            self.at_once
        };
        self.total.min(wanted).min(SWARM_MAX_TOTAL as usize)
    }

    pub fn fit_at_once(&mut self) {
        if !at_once_choices(self.total).contains(&self.at_once) {
            self.at_once = AUTO;
        }
    }

    pub fn heavy(&self) -> bool {
        self.slots() > active_cap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hundred_enemies_can_all_be_on_the_field_when_the_player_asks() {
        let cfg = ArenaCfg {
            total: 100,
            at_once: 100,
            ..Default::default()
        };
        assert_eq!(cfg.slots(), 100);
    }

    #[test]
    fn auto_never_puts_more_on_the_field_than_the_platform_was_measured_for() {
        let cfg = ArenaCfg {
            total: 100,
            ..Default::default()
        };
        assert_eq!(cfg.slots(), active_cap());
        assert!(!cfg.heavy());
    }

    #[test]
    fn asking_for_fewer_enemies_drops_a_field_size_that_no_longer_fits() {
        let mut cfg = ArenaCfg {
            total: 100,
            at_once: 50,
            ..Default::default()
        };
        cfg.fit_at_once();
        assert_eq!(cfg.at_once, 50);
        cfg.total = 25;
        cfg.fit_at_once();
        assert_eq!((cfg.at_once, cfg.slots()), (AUTO, 25.min(active_cap())));
        assert_eq!(at_once_choices(5), vec![AUTO]);
    }

    #[test]
    fn the_squad_reaches_the_boss_mode_size() {
        assert_eq!(squads().last(), Some(&squad_cap()));
    }

    #[test]
    fn a_smaller_squad_leaves_room_for_more_distinct_enemies() {
        assert!(pool_cap(1) >= pool_cap(5));
        assert!(
            pool_cap(20) >= 3,
            "even a full squad keeps some enemy variety"
        );
        assert!(
            pool_cap(1) >= 15,
            "a solo player faces at least fifteen different enemies"
        );
    }
}
