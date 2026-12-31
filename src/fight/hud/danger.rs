use crate::gfx::*;
use crate::poly;
use crate::ui::Align;

pub(super) const BADGE_W: f32 = 24.0;

pub(super) fn shows(ratio: f32) -> bool {
    ratio > 0.0 && ratio < 0.25
}

pub(super) fn draw_badge<P, T>(p: &P, text: &T, s: f32, gt: f32, x: f32, y: f32, side: usize)
where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
{
    let pulse = 0.75 + 0.25 * (gt * 14.0).sin().abs();
    let (w, h) = (BADGE_W, 5.2);
    let shape = super::slant::quad(p, side, x, y, w, h);
    poly::grad_h(
        &shape,
        Color::new(0.9, 0.12, 0.2, 0.95 * pulse),
        Color::new(1.0, 0.42, 0.12, 0.95 * pulse),
    );
    poly::outline(&shape, 0.45 * s, Color::new(1.0, 0.9, 0.8, 0.9 * pulse));
    let label = crate::i18n::tr3("PERIGO", "DANGER", "PELIGRO");
    text(label, x + w / 2.0, y + 4.0, 4.0, WHITE, Align::Center, true);
}
