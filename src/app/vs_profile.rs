use super::*;

const PILL_Y: f32 = 552.0;
const PILL_H: f32 = 30.0;
const PILL_W: f32 = 330.0;
const FLAG_W: f32 = 34.0;
const IMPACT_AT: f32 = 0.45;

fn settle(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

impl App {
    pub(super) fn draw_vs_profiles(&self, t: f32) {
        let k = settle((t - 0.55) / 0.35);
        if k <= 0.0 {
            return;
        }
        for (side, idx) in [self.sel.0, self.sel.1].into_iter().enumerate() {
            self.draw_vs_pill(side, idx, k);
        }
    }

    fn draw_vs_pill(&self, side: usize, idx: usize, k: f32) {
        let Some(profile) = crate::profile::of(&self.reg.chars[idx]) else {
            return;
        };
        let lang = crate::profile::lang();
        let col = rgb(self.reg.chars[idx].color);
        let left = side == 0;
        let slide = (1.0 - k) * 220.0;
        let x = if left {
            40.0 - slide
        } else {
            VW - 40.0 - PILL_W + slide
        };
        self.glass(x, PILL_Y, PILL_W, PILL_H, col, k);
        let flag_x = if left {
            x + 8.0
        } else {
            x + PILL_W - 8.0 - FLAG_W
        };
        let flag_y = PILL_Y + (PILL_H - crate::flag::height_for(FLAG_W)) / 2.0;
        let has_flag = self.ui.flag(&profile.country, flag_x, flag_y, FLAG_W, k);
        let pad = if has_flag { FLAG_W + 16.0 } else { 12.0 };
        let (tx, align) = if left {
            (x + pad, Align::Left)
        } else {
            (x + PILL_W - pad, Align::Right)
        };
        let nationality = profile.nationality.pick(lang).to_uppercase();
        let alignment = profile
            .alignment
            .as_deref()
            .and_then(crate::profile::alignment_label);
        let taken = alignment.map_or(0.0, |(label, _)| self.ui.measure(label, 13.0, true) + 14.0);
        let room = PILL_W - pad - 12.0 - taken;
        let size = (15.0 * room / self.ui.measure(&nationality, 15.0, true).max(1.0)).min(15.0);
        self.ui.text(
            &nationality,
            tx,
            PILL_Y + 20.0,
            size,
            Color::new(1.0, 1.0, 1.0, k),
            align,
            true,
        );
        if let Some((label, rgb3)) = alignment {
            let (cx, calign) = if left {
                (x + PILL_W - 12.0, Align::Right)
            } else {
                (x + 12.0, Align::Left)
            };
            self.ui.text(
                label,
                cx,
                PILL_Y + 20.0,
                13.0,
                Color::new(rgb3[0], rgb3[1], rgb3[2], k),
                calign,
                true,
            );
        }
    }

    pub(super) fn play_vs_impact(&mut self, before: f32, now: f32) {
        if before < IMPACT_AT && now >= IMPACT_AT {
            self.audio.sfx("hitheavy");
            self.audio.sfx("lockin");
        }
    }
}
