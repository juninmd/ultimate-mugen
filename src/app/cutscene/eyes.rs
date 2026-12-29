use super::direction::{Beat, Shot, IDLE};
use super::actors::Cast;
use super::possession::TOGETHER;
use crate::app::arcade::AUDIENCE;
use crate::app::App;
use crate::comic::panel::Panel;
use crate::comic::{ease_out, tone, INK};
use crate::gfx::*;
use crate::ui::{alpha, rgb, VW};
use std::sync::Arc;
use ume_engine::chardef::CharDef;

const OPENS: f32 = 0.35;
const LASTS: f32 = 1.45;
const LEAVES: f32 = 0.22;
const EYE_LINE: f32 = 0.132;
const TALL: f32 = 1180.0;
const HERO: Panel = Panel::new([(-60.0, 120.0), (1340.0, 74.0), (1340.0, 252.0), (-60.0, 298.0)]);
const BOSS: Panel = Panel::new([(-60.0, 316.0), (1340.0, 270.0), (1340.0, 448.0), (-60.0, 494.0)]);

pub(super) fn stares(beat: &Beat, shot: &Shot) -> bool {
    let rivals = shot.cast.iter().filter(|actor| !actor.shadow).count() >= 2;
    rivals && match beat.kind {
        1 | 3 | 4 | 21 | AUDIENCE | TOGETHER => beat.page > 0 && beat.page + 1 == beat.pages,
        10 => beat.page == 0,
        _ => false,
    }
}

pub(super) fn slide(t: f32) -> Option<f32> {
    let since = t - OPENS;
    if !(0.0..LASTS).contains(&since) {
        return None;
    }
    let left = LASTS - since;
    let away = if left < LEAVES { -(1.0 - left / LEAVES).powi(2) } else { 1.0 - ease_out(since / 0.26) };
    Some(away * (VW + 160.0))
}

impl App {
    pub(super) fn stare_down(&mut self, beat: &Beat, cast: &Cast, t: f32) {
        let Some(offset) = slide(t) else { return };
        let form = beat.form;
        for (panel, fighter, who, side) in [(HERO, &cast.hero, self.sel.0, 1.0), (BOSS, &cast.boss, self.sel.1, -1.0)] {
            let Some(fighter) = fighter.clone() else { continue };
            let pose = if side < 0.0 && form >= 2 { -1000 * (form as i32 - 1) - IDLE } else { IDLE };
            let color = rgb(self.reg.chars[who].color);
            self.stare_band(&panel.moved(-offset * side, 0.0, 1.0), &fighter, pose, color, (side, t));
        }
    }

    fn stare_band(&mut self, band: &Panel, fighter: &Arc<CharDef>, pose: i32, color: Color, (side, t): (f32, f32)) {
        let area = band.bounds();
        band.fill(&self.ui, color, crate::poly::lerp_c(INK, color, 0.25));
        set_clip(Some(&band.screen(&self.ui)));
        tone::rush(&self.ui, area, t * 0.7, -side, alpha(WHITE, 0.3));
        tone::halftone(&self.ui, area, tone::Dense::Bottom, alpha(INK, 0.35));
        let [top, bottom, left, right] = self.char_extent(fighter);
        let k = TALL / (bottom - top).max(1.0);
        let (x, y) = band.middle();
        let drift = side * t * 26.0;
        let x = x - side * 190.0 + drift - side * (left + right) * 0.5 * k;
        if let Some(sprite) = self.place_char_k(fighter, pose, 0.0, x, y - (top + (bottom - top) * EYE_LINE) * k, k, side < 0.0) {
            sprite.contour(5.0 * self.ui.s, INK);
            sprite.draw(WHITE);
        }
        set_clip(None);
        band.border(&self.ui, 12.0, INK);
        band.border(&self.ui, 4.0, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bands_enter_hold_still_and_leave() {
        assert!(slide(0.0).is_none() && slide(OPENS + LASTS).is_none() && slide(99.0).is_none());
        assert!(slide(OPENS).unwrap() > VW);
        assert_eq!(slide(OPENS + 0.6), Some(0.0));
        assert!(slide(OPENS + LASTS - 0.01).unwrap() < -VW * 0.8);
    }
}
