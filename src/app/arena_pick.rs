use super::arena_limits::{pool_cap, squads};
use super::team::Team;
use super::*;
use crate::i18n::tr3;

impl App {
    pub(crate) fn arena_take_pick(&mut self, cur: [usize; 2]) {
        if self.mode == Mode::Boss {
            return self.boss_take_pick(cur);
        }
        let me = cur[0];
        let stay = Screen::Select {
            cur,
            picking: 0,
            picked: [None, None],
        };
        if self.team_pick.len() >= self.team_n && !self.arena.random {
            self.arena.foe = me;
            self.arena_launch();
            return;
        }
        if self.already_on_team(me) {
            self.msg = tr3(
                "Este lutador já está na equipe.",
                "This fighter is already on the team.",
                "Este luchador ya está en el equipo.",
            )
            .into();
            self.screen = stay;
            return;
        }
        self.team_pick.push(me);
        self.note_recent(me);
        self.team_pal.push(
            self.pal_pick
                .clamp(1, crate::settings::PALETTE_COUNT as i32),
        );
        if self.team_pick.len() < self.team_n {
            self.screen = stay;
        } else if self.arena.random {
            self.arena_launch();
        } else {
            self.msg = tr3(
                "Agora escolha o inimigo.",
                "Now choose the enemy.",
                "Ahora elige al enemigo.",
            )
            .into();
            self.screen = stay;
        }
    }

    fn arena_launch(&mut self) {
        self.arena_build_team();
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }

    fn arena_build_team(&mut self) {
        let foes = self.arena_foe_slots();
        let team = Team::new(self.team_pick.clone(), foes, true);
        self.sel = (team.members[0][0], team.members[1][0], self.sel.2);
        self.team = Some(team);
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn arena_link_params(
        &mut self,
        enemies: Option<usize>,
        squad: Option<usize>,
        at_once: Option<usize>,
    ) {
        if let Some(n) = enemies {
            self.arena.total = n.clamp(1, ume_engine::matchs::SWARM_MAX_TOTAL as usize);
        }
        if let Some(n) = squad {
            self.arena.squad = n.clamp(1, squads().last().copied().unwrap_or(1));
            self.boss.squad = n.clamp(1, super::boss_squad::squad_cap());
        }
        if let Some(n) = at_once {
            self.arena.at_once = n.min(ume_engine::matchs::SWARM_MAX_TOTAL as usize);
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn arena_link_team(&mut self) {
        if self.mode == Mode::Boss {
            return self.boss_link_team();
        }
        if self.mode != Mode::PowerArena || (self.arena.total <= 1 && self.arena.squad <= 1) {
            return;
        }
        self.arena.random = true;
        let lead = self.sel.0;
        let mates = self
            .opponent_pool()
            .into_iter()
            .filter(|&i| i != lead && !self.reg.chars[i].broken.get() && !self.reg.chars[i].boss);
        self.team_pick = std::iter::once(lead)
            .chain(mates.take(self.arena.squad - 1))
            .collect();
        self.team_n = self.team_pick.len();
        self.team_pal = vec![1; self.team_pick.len()];
        self.arena_build_team();
    }

    fn arena_foe_slots(&self) -> Vec<usize> {
        let slots = self.arena.slots();
        if !self.arena.random {
            return vec![self.arena.foe; slots];
        }
        let mut pool: Vec<usize> = self
            .opponent_pool()
            .into_iter()
            .filter(|i| {
                !self.team_pick.contains(i)
                    && !self.reg.chars[*i].broken.get()
                    && !self.reg.chars[*i].boss
            })
            .collect();
        if pool.is_empty() {
            pool = self.team_pick.clone();
        }
        let mut seed = (get_time() * 1000.0) as u32 | 1;
        let roll = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize
        };
        spread_foes(pool, pool_cap(self.team_pick.len()), slots, roll)
    }
}

pub(crate) fn spread_foes(
    mut pool: Vec<usize>,
    cap: usize,
    slots: usize,
    mut roll: impl FnMut() -> usize,
) -> Vec<usize> {
    let wanted = cap.min(pool.len());
    let mut distinct = Vec::with_capacity(wanted);
    while distinct.len() < wanted {
        distinct.push(pool.swap_remove(roll() % pool.len()));
    }
    if distinct.is_empty() {
        return Vec::new();
    }
    (0..slots).map(|k| distinct[k % distinct.len()]).collect()
}

#[cfg(test)]
mod tests {
    use super::spread_foes;

    fn counter() -> impl FnMut() -> usize {
        let mut n = 7usize;
        move || {
            n = n.wrapping_mul(2_654_435_761).wrapping_add(11);
            n >> 3
        }
    }

    #[test]
    fn a_large_roster_fills_the_field_with_as_many_different_foes_as_the_cap_allows() {
        let slots = 12;
        let foes = spread_foes((0..40).collect(), 6, slots, counter());
        assert_eq!(foes.len(), slots);
        let mut kinds = foes.clone();
        kinds.sort_unstable();
        kinds.dedup();
        assert_eq!(kinds.len(), 6);
        for k in &kinds {
            assert_eq!(
                foes.iter().filter(|f| *f == k).count(),
                2,
                "copies are spread evenly, no fighter floods the field"
            );
        }
    }

    #[test]
    fn a_boss_squad_filled_by_the_cpu_has_no_repeats_while_the_roster_lasts() {
        let mut allies = spread_foes((0..25).collect(), 19, 19, counter());
        allies.sort_unstable();
        allies.dedup();
        assert_eq!(allies.len(), 19);
    }

    #[test]
    fn a_small_roster_uses_every_fighter_it_has() {
        let foes = spread_foes(vec![3, 9], 6, 5, counter());
        assert_eq!(foes.len(), 5);
        assert!(foes.contains(&3) && foes.contains(&9));
    }

    #[test]
    fn an_empty_roster_yields_no_foes_instead_of_panicking() {
        assert!(spread_foes(Vec::new(), 6, 12, counter()).is_empty());
    }
}
