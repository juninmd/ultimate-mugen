use super::actors::Cast;
use super::bust;
use super::direction::{Beat, Shot, IDLE};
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
const LEAD: f32 = 190.0;
const CONTOUR: f32 = 5.0;
const EDGE: f32 = 6.0;
const MODEL_VIEW: f32 = 0.36;
const MODEL_CROWN: f32 = 0.86;
const HERO: Panel = Panel::new([
    (-60.0, 106.0),
    (1340.0, 60.0),
    (1340.0, 252.0),
    (-60.0, 298.0),
]);
const BOSS: Panel = Panel::new([
    (-60.0, 316.0),
    (1340.0, 270.0),
    (1340.0, 462.0),
    (-60.0, 508.0),
]);

pub(super) fn stares(beat: &Beat, shot: &Shot) -> bool {
    let rivals = shot.cast.iter().filter(|actor| !actor.shadow).count() >= 2;
    rivals
        && match beat.kind {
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
    let away = if left < LEAVES {
        -(1.0 - left / LEAVES).powi(2)
    } else {
        1.0 - ease_out(since / 0.26)
    };
    Some(away * (VW + 160.0))
}

fn inside(band: &Panel, x: f32) -> (f32, f32) {
    let [a, b, c, d] = band.corners;
    let at = |from: (f32, f32), to: (f32, f32)| {
        from.1 + (to.1 - from.1) * (x - from.0) / (to.0 - from.0)
    };
    (at(a, b) + EDGE, at(d, c) - EDGE)
}

impl App {
    pub(super) fn stare_down(&mut self, beat: &Beat, cast: &Cast, t: f32) {
        let Some(offset) = slide(t) else { return };
        let form = beat.form;
        for (panel, fighter, who, side) in [
            (HERO, &cast.hero, self.sel.0, 1.0),
            (BOSS, &cast.boss, self.sel.1, -1.0),
        ] {
            let Some(fighter) = fighter.clone() else {
                continue;
            };
            let pose = if side < 0.0 && form >= 2 {
                -1000 * (form as i32 - 1) - IDLE
            } else {
                IDLE
            };
            let color = rgb(self.reg.chars[who].color);
            self.stare_band(
                &panel.moved(-offset * side, 0.0, 1.0),
                &fighter,
                pose,
                color,
                (side, t),
            );
        }
    }

    fn stare_band(
        &mut self,
        band: &Panel,
        fighter: &Arc<CharDef>,
        pose: i32,
        color: Color,
        (side, t): (f32, f32),
    ) {
        let area = band.bounds();
        band.fill(&self.ui, color, crate::poly::lerp_c(INK, color, 0.25));
        set_clip(Some(&band.screen(&self.ui)));
        tone::rush(&self.ui, area, t * 0.7, -side, alpha(WHITE, 0.3));
        tone::halftone(&self.ui, area, tone::Dense::Bottom, alpha(INK, 0.35));
        let x = band.middle().0 - side * (LEAD - t * 26.0);
        let (top, bottom) = inside(band, x);
        if crate::model3d::is_3d(&fighter.id) {
            let tall = (bottom - top) / MODEL_VIEW;
            crate::model3d::draw_tinted(
                &fighter.id,
                pose,
                0,
                [
                    self.ui.x(x),
                    self.ui.y(top + tall * MODEL_CROWN),
                    tall * self.ui.s,
                ],
                side < 0.0,
                WHITE,
            );
        } else if let Some(bust) = bust::of(fighter, pose) {
            let k = (bottom - top) / bust.tall;
            if let Some(sprite) = self.place_char_k(
                fighter,
                pose,
                bust.clock,
                x - side * bust.x * k,
                top - bust.top * k,
                k,
                side < 0.0,
            ) {
                sprite.contour(CONTOUR * self.ui.s, INK);
                sprite.draw(WHITE);
            }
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

    #[test]
    fn the_inside_of_a_band_follows_its_slant() {
        let (left, right) = (inside(&HERO, 100.0), inside(&HERO, 1100.0));
        assert!(right.0 < left.0 - 20.0);
        assert!((left.1 - left.0 - (right.1 - right.0)).abs() < 0.01 && left.1 - left.0 > 175.0);
        assert!(inside(&HERO, 640.0).1 < inside(&BOSS, 640.0).0);
    }
}
