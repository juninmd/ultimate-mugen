use super::*;

pub const ARCADE_BOSS_BARS: u32 = 5;

pub fn bars_left(life: f32, life_max: f32, bars: u32) -> u32 {
    let bar = (life_max / bars.max(1) as f32).max(1.0);
    (life.clamp(0.0, life_max.max(0.0)) / bar).ceil() as u32
}

impl Fighter {
    pub fn climbs_by_bars(&self, final_boss: bool) -> bool {
        final_boss && self.side == 1 && !self.is_helper && self.life_bars > 1
    }

    fn form_due(&self) -> u8 {
        let forms = self.form_count() as u32;
        let steps = self.life_bars.saturating_sub(1).max(1);
        let lost =
            self.life_bars
                .saturating_sub(bars_left(self.life, self.life_max, self.life_bars));
        (lost * forms / steps).min(forms) as u8
    }
}

impl Match {
    pub fn grant_arcade_boss_life(&mut self) {
        for f in self
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.side == 1 && !f.possessed)
        {
            f.life_max *= ARCADE_BOSS_BARS as f32;
            f.life = f.life_max;
            f.ikemen.red_life = f.life_max;
            f.life_bars = ARCADE_BOSS_BARS;
        }
        if self.round_ticks > 0 {
            self.round_ticks = self.round_ticks.saturating_mul(ARCADE_BOSS_BARS as i32);
            self.timer = self.round_ticks;
        }
    }

    pub(super) fn climb_final_boss(&mut self) {
        if !self.final_boss || self.pause.is_some() {
            return;
        }
        let (buf, len) = self.root_index_buf();
        for &i in &buf[..len] {
            let f = &self.fighters[i];
            if !f.climbs_by_bars(self.final_boss)
                || f.ikemen.standby
                || f.life <= 0.0
                || f.form >= f.form_due()
            {
                continue;
            }
            let cost = f.next_form_cost().unwrap_or(0.0);
            self.fighters[i].power += cost;
            if !self.try_transform(i) {
                self.fighters[i].power -= cost;
            }
        }
    }
}
