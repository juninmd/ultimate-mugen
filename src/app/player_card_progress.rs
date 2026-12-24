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

    pub(crate) fn bout_summary(&self, won: bool, fighter: &str) -> Bout {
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
            daily_boss: self.mode == Mode::Boss && self.boss.daily,
            squad: m.roots().filter(|f| f.side == 0).count() as u32,
            teams: if m.power_arena && m.boss.is_none() { m.arena_teams() as u32 } else { 0 },
            ring_outs: self.session.as_ref().map_or(0, |s| s.hud.squad_ring_outs()),
        }
    }

    pub(crate) fn daily_done(&self) -> usize {
        if self.player.daily.date != crate::tower::utc_date_key() {
            return 0;
        }
        self.player.daily.done.iter().filter(|&&d| d).count()
    }

    pub(super) fn daily_badge(&self, x: f32, y: f32, shown: f32) {
        let done = self.daily_done();
        let full = done >= crate::player_card::DAILY_SLOTS;
        let tint = if full { hex("#2ecc71") } else { hex("#ffcc33") };
        self.ui.rect(x, y, 50.0, 24.0, Color::new(0.02, 0.01, 0.06, 0.78 * shown));
        self.ui.rect(x, y + 21.0, 50.0, 3.0, Color { a: shown, ..tint });
        let label = format!("{done}/{}", crate::player_card::DAILY_SLOTS);
        self.ui.text(&label, x + 25.0, y + 17.0, 16.0, Color { a: shown, ..tint }, Align::Center, true);
    }
}
