use super::slant;
use crate::gfx::*;
use crate::poly;
use crate::ui::{hex, Align};
use ume_engine::fighter::Fighter;

const HEIGHT: f32 = 1.5;
const GUARD_CRUSH_STATE: i32 = 5400;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw<P, T>(
    p: &P,
    text: &T,
    s: f32,
    gt: f32,
    f: &Fighter,
    strip: (f32, f32, f32),
    alert: (f32, f32, f32),
    side: usize,
) where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
{
    if f.ikemen.guard_max <= 0.0 {
        return;
    }
    let ratio = (f.ikemen.guard_points / f.ikemen.guard_max).clamp(0.0, 1.0);
    let (x, y, w) = strip;
    let base = slant::quad(p, side, x, y, w, HEIGHT);
    poly::solid(
        &slant::grown(p, side, x, y, w, HEIGHT, 0.5),
        Color::new(0.03, 0.02, 0.08, 0.85),
    );
    poly::solid(&base, Color::new(0.10, 0.14, 0.24, 0.9));
    let filled = w * ratio;
    if filled > 0.5 {
        let from = if side == 0 { x + w - filled } else { x };
        let fill = slant::quad(p, side, from, y, filled, HEIGHT);
        if ratio > 0.6 {
            poly::grad_h(&fill, hex("#38bdf8"), hex("#0284c7"));
        } else if ratio > 0.3 {
            poly::grad_h(&fill, hex("#fbbf24"), hex("#d97706"));
        } else {
            let strobe = 0.7 + 0.3 * (gt * 16.0).sin().abs();
            poly::solid(&fill, Color::new(0.95 * strobe, 0.2, 0.2, 0.95));
        }
    }
    if f.ikemen.guard_break || f.state_no == GUARD_CRUSH_STATE {
        let pulse = 0.8 + 0.2 * (gt * 18.0).sin().abs();
        super::alert_plate::draw(p, s, alert, side, Color::new(1.0, 0.35, 0.3, pulse));
        let label = crate::i18n::tr3("QUEBRA DE GUARDA", "GUARD CRUSH", "GUARD CRUSH");
        text(
            label,
            alert.0 + alert.2 / 2.0,
            alert.1 + 5.2,
            4.3,
            WHITE,
            Align::Center,
            true,
        );
    }
}
