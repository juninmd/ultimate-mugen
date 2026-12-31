use super::slant;
use crate::gfx::*;
use crate::poly;
use crate::ui::Align;
use ume_engine::fighter::Fighter;

const CELL_W: f32 = 8.4;
const CELL_H: f32 = 4.4;
const STEP_W: f32 = CELL_W + 2.0;
const TEXT_SIZE: f32 = 3.4;
const NUMERALS: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];

pub(super) struct Row<'a, P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)> {
    pub p: &'a P,
    pub text: &'a T,
    pub s: f32,
    pub gt: f32,
    pub side: usize,
    pub x: f32,
    pub y: f32,
    pub colors: [Color; 4],
}

pub(super) fn width(f: &Fighter) -> f32 {
    let steps = f.form_count();
    if steps < 2 || !f.alive {
        return 0.0;
    }
    steps as f32 * STEP_W
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    row: &Row<P, T>,
    f: &Fighter,
) {
    let steps = f.form_count();
    if steps < 2 || !f.alive {
        return;
    }
    let next = usize::from(f.form);
    let affordable = f.next_form_cost().is_some_and(|cost| f.power >= cost);
    let pulse = 0.55 + 0.45 * (row.gt * 6.0).sin().abs();
    for index in 0..steps {
        let x = row.x + index as f32 * STEP_W;
        let color = row.colors[index.min(3)];
        let cell = slant::quad(row.p, row.side, x, row.y, CELL_W, CELL_H);
        poly::solid(
            &slant::grown(row.p, row.side, x, row.y, CELL_W, CELL_H, 0.6),
            Color::new(0.03, 0.02, 0.09, 0.9),
        );
        let current = index == next;
        let fill = if index < next {
            1.0
        } else if current {
            let cost = f
                .base_def
                .forms
                .get(index)
                .map_or(1000.0, |form| form.cost)
                .max(1.0);
            (f.power / cost).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if fill > 0.02 {
            let strength = if current && affordable {
                0.45 + 0.5 * pulse
            } else if current {
                0.5
            } else {
                0.95
            };
            let from = if row.side == 0 {
                x
            } else {
                x + CELL_W * (1.0 - fill)
            };
            poly::solid(
                &slant::quad(row.p, row.side, from, row.y, CELL_W * fill, CELL_H),
                poly::with_a(color, strength),
            );
        }
        let edge = if index < next || current {
            poly::with_a(color, 0.9)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.3)
        };
        poly::outline(&cell, 0.35 * row.s, edge);
        let ink = Color::new(1.0, 1.0, 1.0, if index <= next { 1.0 } else { 0.55 });
        (row.text)(
            NUMERALS[index.min(NUMERALS.len() - 1)],
            x + CELL_W / 2.0,
            row.y + CELL_H - 1.0,
            TEXT_SIZE,
            ink,
            Align::Center,
            true,
        );
    }
}
