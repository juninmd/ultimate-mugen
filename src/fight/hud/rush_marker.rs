use super::{alert_plate, slant};
use crate::gfx::*;
use crate::poly;
use crate::ui::Align;

const TIME_HEIGHT: f32 = 1.0;

pub(super) fn draw<P, T>(
    p: &P,
    text: &T,
    s: f32,
    gt: f32,
    window: Option<f32>,
    frame: (f32, f32, f32),
    side: usize,
) where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
{
    let Some(left) = window else {
        return;
    };
    let (x, y, w) = frame;
    let pulse = 0.8 + 0.2 * (gt * 14.0).sin().abs();
    let accent = Color::new(0.35, 0.85, 1.0, 0.95 * pulse);
    alert_plate::draw(p, s, frame, side, accent);
    let time = slant::quad(
        p,
        side,
        x + 2.0,
        y + alert_plate::HEIGHT - 1.7,
        (w - 4.0) * left,
        TIME_HEIGHT,
    );
    poly::solid(&time, accent);
    text(
        "RUSH CANCEL",
        x + w / 2.0,
        y + 4.7,
        4.3,
        WHITE,
        Align::Center,
        true,
    );
}
