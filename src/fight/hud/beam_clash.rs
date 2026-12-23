use super::palette::side_color;
use crate::gfx::*;
use crate::ui::Align;
use ume_engine::matchs::{Match, BASE_W};

pub(super) const BAR_W: f32 = 170.0;
pub(super) const BAR_H: f32 = 7.0;
pub(super) const BAR_Y: f32 = 150.0;

pub(super) fn left_share(m: &Match) -> Option<f32> {
    let c = m.beam_clash?;
    let first_on_left = m
        .fighters
        .iter()
        .find(|f| f.id == c.owners[0])
        .is_none_or(|f| f.side == 0);
    let share = (c.share() + 1.0) / 2.0;
    Some(if first_on_left { share } else { 1.0 - share })
}

pub(super) fn draw<P, O>(p: &P, outlined: &O, s: f32, gt: f32, m: &Match)
where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let (Some(left), Some(c)) = (left_share(m), m.beam_clash) else {
        return;
    };
    let x0 = BASE_W / 2.0 - BAR_W / 2.0;
    let o = p(x0 - 1.5, BAR_Y - 1.5);
    draw_rectangle(
        o.x,
        o.y,
        (BAR_W + 3.0) * s,
        (BAR_H + 3.0) * s,
        Color::new(0.05, 0.02, 0.1, 0.85),
    );
    let a = p(x0, BAR_Y);
    draw_rectangle(a.x, a.y, BAR_W * left * s, BAR_H * s, side_color(0));
    let b = p(x0 + BAR_W * left, BAR_Y);
    draw_rectangle(b.x, b.y, BAR_W * (1.0 - left) * s, BAR_H * s, side_color(1));
    let spark = p(x0 + BAR_W * left - 1.5, BAR_Y - 3.0);
    draw_rectangle(spark.x, spark.y, 3.0 * s, (BAR_H + 6.0) * s, WHITE);
    let pulse = 0.7 + 0.3 * (gt * 18.0).sin().abs();
    let label = crate::i18n::tr3(
        "APERTE OS BOTÕES!",
        "MASH THE BUTTONS!",
        "¡MACHACA LOS BOTONES!",
    );
    outlined(
        label,
        BASE_W / 2.0,
        BAR_Y - 5.0,
        9.0 * (0.95 + 0.05 * pulse),
        Color::new(1.0, 0.85, 0.3, pulse),
        Align::Center,
    );
    let t = c.remaining() as f32 / ume_engine::matchs::BEAM_CLASH_TICKS as f32;
    let r = p(x0, BAR_Y + BAR_H + 2.5);
    draw_rectangle(
        r.x,
        r.y,
        BAR_W * t * s,
        1.2 * s,
        Color::new(1.0, 1.0, 1.0, 0.6),
    );
}
