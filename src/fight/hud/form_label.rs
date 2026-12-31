use super::{form_status, slant};
use crate::gfx::*;
use crate::poly;
use crate::ui::{Align, Ui};
use ume_engine::fighter::Fighter;

const TEXT_SIZE: f32 = 4.0;
const HEIGHT: f32 = 5.4;

fn label(f: &Fighter) -> String {
    let name = f.active_form_name();
    let mut label = if name.is_empty() {
        crate::i18n::tr3("DESPERTO", "AWAKENED", "DESPIERTO").to_string()
    } else {
        crate::i18n::fighter_lines::shown(name).to_uppercase()
    };
    if let Some(risk) = form_status::risk(f) {
        label.push_str(" · ");
        label.push_str(&risk);
    }
    label
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw<P, T>(
    p: &P,
    text: &T,
    ui: &Ui,
    s: f32,
    gt: f32,
    f: &Fighter,
    side: usize,
    outer: f32,
    y: f32,
) where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
{
    if f.form == 0 || !f.alive {
        return;
    }
    let [r, g, b] = crate::vfx::Vfx::form_color(f);
    let color = Color::new(r, g, b, 1.0);
    let pulse = 0.8 + 0.2 * (gt * 6.0).sin();
    let label = label(f);
    let w = measure_text(
        &label,
        Some(&ui.display),
        (TEXT_SIZE * s).max(9.0) as u16,
        1.0,
    )
    .width
        / s
        + 8.0;
    let x = if side == 0 { outer } else { outer - w };
    let shape = slant::quad(p, side, x, y, w, HEIGHT);
    let (dark, lit) = (
        poly::with_a(poly::shade(color, 0.3), 0.92),
        poly::with_a(poly::shade(color, 0.75), 0.92 * pulse),
    );
    if side == 0 {
        poly::grad_h(&shape, lit, dark)
    } else {
        poly::grad_h(&shape, dark, lit)
    }
    poly::outline(
        &shape,
        0.4 * s,
        poly::with_a(poly::shade(color, 1.4), 0.7 * pulse),
    );
    text(
        &label,
        x + w / 2.0,
        y + 4.1,
        TEXT_SIZE,
        WHITE,
        Align::Center,
        true,
    );
}
