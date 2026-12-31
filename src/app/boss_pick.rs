use super::arena_pick::spread_foes;
use super::boss_squad::squad_cap;
use super::team::Team;
use super::*;
use crate::i18n::tr3;
use crate::session::Session;
use crate::tower::{daily_seed, utc_date_key};
use ume_engine::matchs::{BOSS_ATTACK_FACTOR, BOSS_LIFE_FACTOR, BOSS_SPEED_FACTOR};

pub(crate) fn daily_slot(seed: u64, len: usize) -> Option<usize> {
    (len > 0).then(|| (seed % len as u64) as usize)
}

pub(crate) fn shared_palettes(squad: &[usize], picked: &[i32]) -> Vec<i32> {
    squad
        .iter()
        .enumerate()
        .map(|(k, r)| {
            picked
                .get(k)
                .or_else(|| {
                    squad
                        .iter()
                        .position(|s| s == r)
                        .and_then(|first| picked.get(first))
                })
                .copied()
                .unwrap_or(1)
        })
        .collect()
}

pub(crate) fn rules_line() -> String {
    format!(
        "{}x {} · {}x {} · {}x {} · {}",
        BOSS_LIFE_FACTOR as u32,
        tr3("VIDA", "LIFE", "VIDA"),
        BOSS_ATTACK_FACTOR as u32,
        tr3("FORÇA", "POWER", "FUERZA"),
        BOSS_SPEED_FACTOR,
        tr3("VELOCIDADE", "SPEED", "VELOCIDAD"),
        tr3("ENERGIA INFINITA", "INFINITE METER", "ENERGÍA INFINITA"),
    )
}

impl App {
    pub(crate) fn boss_pool(&self) -> Vec<usize> {
        self.opponent_pool()
            .into_iter()
            .filter(|&i| !self.reg.chars[i].broken.get())
            .collect()
    }

    pub(crate) fn daily_boss(&self) -> Option<usize> {
        let pool = self.boss_pool();
        daily_slot(daily_seed(&utc_date_key()), pool.len()).map(|k| pool[k])
    }

    pub(crate) fn open_boss_setup(&mut self) {
        self.set_mode(Mode::Boss);
        crate::boss_arena::art::prefetch();
        self.audio.sfx("confirm");
        self.screen = Screen::ArenaSetup {
            row: super::boss_setup::ROW_GO,
        };
    }

    pub(crate) fn boss_begin_pick(&mut self) {
        self.boss.squad = self.boss.squad.clamp(1, squad_cap());
        self.team_n = self.boss.picks();
        self.team_pick.clear();
        self.team_pal.clear();
        self.team = None;
        self.audio.sfx("confirm");
        self.screen = Screen::Select {
            cur: [self.sel.0, self.sel.1],
            picking: 0,
            picked: [None, None],
        };
    }

    pub(crate) fn boss_take_pick(&mut self, cur: [usize; 2]) {
        let me = cur[0];
        let stay = Screen::Select {
            cur,
            picking: 0,
            picked: [None, None],
        };
        if self.team_pick.len() >= self.team_n {
            self.boss_launch(me);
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
        } else if let Some(boss) = self.daily_boss().filter(|_| self.boss.daily) {
            self.boss_launch(boss);
        } else {
            self.msg = tr3(
                "Agora escolha o chefe.",
                "Now choose the boss.",
                "Ahora elige al jefe.",
            )
            .into();
            self.screen = stay;
        }
    }

    pub(crate) fn boss_launch(&mut self, boss: usize) {
        let squad = self.boss_squad(boss);
        self.team_pal = shared_palettes(&squad, &self.team_pal);
        self.sel = (squad[0], boss, self.sel.2);
        self.team = Some(Team::new(squad, vec![boss], true));
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }

    fn boss_squad(&self, boss: usize) -> Vec<usize> {
        let want = self.boss.squad.clamp(1, squad_cap());
        let mut squad: Vec<usize> = self.team_pick.iter().copied().take(want).collect();
        if squad.is_empty() {
            squad.push(self.sel.0);
        }
        if squad.len() < want {
            let pool: Vec<usize> = self
                .boss_pool()
                .into_iter()
                .filter(|&i| i != boss && !squad.contains(&i) && !self.reg.chars[i].boss)
                .collect();
            let mut seed = (get_time() * 1000.0) as u32 | 1;
            let roll = move || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as usize
            };
            let missing = want - squad.len();
            let mut fill = spread_foes(pool, missing, missing, roll);
            if fill.is_empty() {
                fill = (0..missing).map(|k| squad[k % squad.len()]).collect();
            }
            squad.extend(fill);
        }
        squad
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn boss_link_team(&mut self) {
        self.team_pick = vec![self.sel.0];
        self.team_pal = vec![1];
        self.boss_launch(self.sel.1);
    }

    pub(crate) fn arena_session(&self, sess: &mut Session) {
        sess.vfx.comic.on = self.mode.told_as_a_comic();
        match self.mode {
            Mode::PowerArena => {
                sess.m.enable_power_arena();
                crate::void_arena::take_over(sess);
                sess.m.enable_swarm(self.arena.total as u32);
                if self.arena.ring_out {
                    sess.m.enable_ring_out();
                }
                if self.arena.teams > 2 {
                    sess.m.enable_factions(self.arena.teams);
                    let title =
                        crate::arena_rules::teams_title(self.arena.teams, self.arena.ring_out);
                    sess.vfx.banner(
                        &title,
                        &crate::arena_rules::teams_line(self.arena.teams),
                        [0.24, 1.0, 0.54],
                    );
                } else if self.arena.ring_out {
                    sess.vfx.banner(
                        crate::arena_rules::banner_title(),
                        &crate::arena_rules::rule_line(true),
                        [1.0, 0.78, 0.2],
                    );
                }
            }
            Mode::Boss if sess.m.enable_boss() => {
                crate::boss_arena::take_over(sess);
                sess.vfx.banner(
                    tr3("MODO BOSS", "BOSS MODE", "MODO JEFE"),
                    &rules_line(),
                    [1.0, 0.3, 0.36],
                );
            }
            Mode::Arena3d => self.arena3d_session(sess),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::daily_slot;

    #[test]
    fn the_daily_boss_is_stable_for_a_day_and_changes_with_the_date() {
        let roster = 37;
        let today = crate::tower::daily_seed("2026-12-21");
        assert_eq!(daily_slot(today, roster), daily_slot(today, roster));
        let picks: Vec<usize> = (1..=28)
            .map(|d| {
                daily_slot(crate::tower::daily_seed(&format!("2026-02-{d:02}")), roster).unwrap()
            })
            .collect();
        let mut distinct = picks.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert!(
            distinct.len() > 10,
            "a month of daily bosses rotates through the roster, got {distinct:?}"
        );
        assert!(picks.iter().all(|&k| k < roster));
    }

    #[test]
    fn copies_of_a_fighter_share_one_palette_so_the_web_loads_each_fighter_once() {
        let squad = [4, 9, 2, 7, 2, 7, 4];
        let pals = super::shared_palettes(&squad, &[3, 5]);
        assert_eq!(pals, vec![3, 5, 1, 1, 1, 1, 3]);
        let mut pairs: Vec<(usize, i32)> = squad.iter().copied().zip(pals).collect();
        pairs.sort_unstable();
        pairs.dedup();
        assert_eq!(pairs.len(), 4, "one sprite set per distinct fighter");
    }

    #[test]
    fn an_empty_roster_has_no_daily_boss() {
        assert_eq!(daily_slot(42, 0), None);
    }
}
