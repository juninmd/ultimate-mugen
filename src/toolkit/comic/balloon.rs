use super::lettering::{spoken_line, spoken_width};
use super::{hash, spring_in, CREAM, FELT, INK};
use crate::gfx::*;
use crate::poly;
use crate::ui::{Align, Ui};
use std::f32::consts::TAU;

const LINE: f32 = 1.22;
const EDGE: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Talk,
    Shout,
}

pub fn tone_of(text: &str) -> Tone {
    if text.trim_end().ends_with('!') {
        Tone::Shout
    } else {
        Tone::Talk
    }
}

pub struct Balloon<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub size: f32,
    pub tail: (f32, f32),
    pub accent: Color,
}

fn outline(tone: Tone, (rx, ry): (f32, f32), grow: f32) -> Vec<(f32, f32)> {
    let (points, power) = match tone {
        Tone::Talk => (40, 0.72),
        Tone::Shout => (44, 0.8),
    };
    (0..points)
        .map(|i| {
            let angle = i as f32 * TAU / points as f32;
            let bend = |v: f32| v.signum() * v.abs().powf(power);
            let spike = if tone == Tone::Shout && i % 2 == 0 {
                1.1 + 0.16 * hash(i as f32)
            } else {
                1.0
            };
            (
                bend(angle.cos()) * (rx * spike + grow),
                bend(angle.sin()) * (ry * spike + grow),
            )
        })
        .collect()
}

fn body(ui: &Ui, at: (f32, f32), shape: &[(f32, f32)], k: f32, color: Color) {
    let points: Vec<Vec2> = shape
        .iter()
        .map(|(x, y)| vec2(ui.x(at.0 + x * k), ui.y(at.1 + y * k)))
        .collect();
    poly::solid(&points, color);
}

fn tail(ui: &Ui, at: (f32, f32), tip: (f32, f32), half: f32, k: f32, color: Color) {
    let (dx, dy) = (tip.0 - at.0, tip.1 - at.1);
    let length = (dx * dx + dy * dy).sqrt().max(1.0);
    let side = (-dy / length * half * k, dx / length * half * k);
    let end = (at.0 + dx * k, at.1 + dy * k);
    let points = [
        (at.0 + side.0, at.1 + side.1),
        end,
        (at.0 - side.0, at.1 - side.1),
    ];
    poly::solid(&points.map(|(x, y)| vec2(ui.x(x), ui.y(y))), color);
}

impl Balloon<'_> {
    pub fn draw(&self, ui: &Ui, t: f32) {
        let k = spring_in(t / 0.24);
        if t <= 0.0 || self.text.is_empty() {
            return;
        }
        let tone = tone_of(self.text);
        let lines = crate::profile::wrap(self.text, self.wide, |line| {
            spoken_width(ui, line, self.size)
        });
        let widest = lines
            .iter()
            .map(|line| spoken_width(ui, line, self.size))
            .fold(0.0, f32::max);
        let tall = lines.len() as f32 * self.size * LINE;
        let radii = (
            widest * 0.5 + self.size * 1.35,
            tall * 0.5 + self.size * 0.95,
        );
        let at = (self.x, self.y);
        let reach = ((self.tail.0 - at.0).powi(2) + (self.tail.1 - at.1).powi(2))
            .sqrt()
            .max(1.0);
        let tip = (
            self.tail.0 + (self.tail.0 - at.0) / reach * EDGE * 3.0,
            self.tail.1 + (self.tail.1 - at.1) / reach * EDGE * 3.0,
        );
        let half = self.size * 0.62;
        tail(ui, at, tip, half + EDGE * 1.3, k, INK);
        body(ui, at, &outline(tone, radii, EDGE), k, INK);
        body(ui, at, &outline(tone, radii, 0.0), k, FELT);
        tail(ui, at, self.tail, half, k, FELT);
        if k < 0.7 {
            return;
        }
        let first = self.y - tall * 0.5 + self.size * 0.92;
        for (row, line) in lines.iter().enumerate() {
            let x = self.x - spoken_width(ui, line, self.size) / 2.0;
            spoken_line(
                ui,
                line,
                (x, first + row as f32 * self.size * LINE),
                self.size,
                (INK, self.accent),
                t,
            );
        }
    }
}

pub struct Caption<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub size: f32,
}

impl Caption<'_> {
    pub fn draw(&self, ui: &Ui, t: f32) -> f32 {
        if t <= 0.0 || self.text.is_empty() {
            return 0.0;
        }
        let k = super::ease_out(t / 0.25);
        let lines = crate::profile::wrap(self.text, self.wide, |line| {
            ui.measure(line, self.size, false)
        });
        let widest = lines
            .iter()
            .map(|line| ui.measure(line, self.size, false))
            .fold(0.0, f32::max);
        let (w, h) = (
            widest + self.size * 1.3,
            lines.len() as f32 * self.size * LINE + self.size * 0.7,
        );
        let shift = (1.0 - k) * -40.0;
        let shape = |x: f32, y: f32| {
            [
                (x + 5.0, y),
                (x + w, y + 2.0),
                (x + w - 5.0, y + h),
                (x, y + h - 2.0),
            ]
            .map(|(x, y)| vec2(ui.x(x + shift), ui.y(y)))
        };
        poly::solid(
            &shape(self.x + 5.0, self.y + 6.0),
            Color::new(INK.r, INK.g, INK.b, 0.4 * k),
        );
        let paper = shape(self.x, self.y);
        poly::solid(&paper, Color::new(CREAM.r, CREAM.g, CREAM.b, k));
        poly::outline(&paper, 2.5 * ui.s, Color::new(INK.r, INK.g, INK.b, k));
        for (row, line) in lines.iter().enumerate() {
            let y = self.y + self.size * 1.18 + row as f32 * self.size * LINE;
            ui.text(
                line,
                self.x + self.size * 0.65 + shift,
                y,
                self.size,
                Color::new(INK.r, INK.g, INK.b, k),
                Align::Left,
                false,
            );
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_ends_in_an_exclamation_is_shouted() {
        assert_eq!(tone_of("Levanta a guarda! "), Tone::Shout);
        assert_eq!(tone_of("Você chegou até aqui..."), Tone::Talk);
        assert_eq!(tone_of(""), Tone::Talk);
    }

    #[test]
    fn the_ink_of_a_balloon_always_surrounds_its_paper() {
        for tone in [Tone::Talk, Tone::Shout] {
            let (paper, ink) = (
                outline(tone, (120.0, 60.0), 0.0),
                outline(tone, (120.0, 60.0), EDGE),
            );
            for (p, i) in paper.iter().zip(&ink) {
                assert!(i.0.hypot(i.1) > p.0.hypot(p.1));
            }
        }
    }
}
