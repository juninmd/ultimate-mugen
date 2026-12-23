use super::*;
use crate::player_card::{Bout, Challenge};

impl App {
    pub(crate) fn daily_key(&self) -> (String, u64, Vec<String>) {
        let date = crate::tower::utc_date_key();
        let seed = crate::tower::daily_seed(&format!("challenges-{date}"));
        let roster = self
            .reg
            .chars
            .iter()
            .filter(|c| !c.mugen && !c.boss)
            .map(|c| c.id.clone())
            .collect();
        (date, seed, roster)
    }

    pub(crate) fn daily_challenges(&self) -> Vec<Challenge> {
        let (_, seed, roster) = self.daily_key();
        self.player.daily_list(seed, &roster)
    }

    pub(crate) fn daily_progress(
        &self,
    ) -> (
        [u32; crate::player_card::DAILY_SLOTS],
        [bool; crate::player_card::DAILY_SLOTS],
    ) {
        let (date, _, _) = self.daily_key();
        if self.player.daily.date == date {
            (self.player.daily.progress, self.player.daily.done)
        } else {
            Default::default()
        }
    }

    pub(super) fn bout_summary(&self, won: bool, fighter: &str) -> Bout {
        let stats = crate::match_stats::snapshot();
        let Some(m) = self.session.as_ref().map(|s| &s.m) else {
            return Bout {
                won,
                fighter: fighter.to_string(),
                ..Bout::default()
            };
        };
        let (life, max) = m
            .roots()
            .filter(|f| f.side == 0)
            .fold((0.0f32, 0.0f32), |a, f| {
                (a.0 + f.life.max(0.0), a.1 + f.life_max)
            });
        Bout {
            won,
            fighter: fighter.to_string(),
            best_combo: stats.best_combo[0].max(0) as u32,
            life_pct: if max > 0.0 {
                (life / max * 100.0).round() as u32
            } else {
                0
            },
            seconds: (stats.ticks.max(0) / 60) as u32,
            arena_kos: if m.power_arena && m.boss.is_none() {
                m.swarm.as_ref().map_or(0, |s| s.kills)
            } else {
                0
            },
            boss: self.mode == Mode::Boss,
        }
    }
}
