use crate::gfx::*;
use crate::poly;
use crate::render::Gfx;
use crate::ui::{hex, Align};
use bust::Bust;
use motion::Motion;
use plate::Plate;
use shapes::{arc, haze, spark};
use std::f32::consts::{FRAC_PI_2, TAU};
use ume_engine::fighter::Fighter;
use ume_engine::form_wheel::{slot_angle, Reach, WheelOption, LATCH_TICKS};
use ume_engine::matchs::{Match, BASE_W};

mod bust;
mod info;
mod medallion;
mod motion;
mod plate;
mod shapes;

const CORE: f32 = 20.0;
const ORBIT: f32 = 38.0;
const EDGE: f32 = 54.0;
const EMBLEM: f32 = 29.0;
const CENTER_Y: f32 = 113.0;
const SIDE_X: f32 = 0.155;
const INK: Color = Color::new(0.035, 0.025, 0.1, 1.0);
const GOLD: &str = "#ffd76a";

pub(super) struct Pen<
    'a,
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
    O: Fn(&str, f32, f32, f32, Color, Align),
> {
    pub g: &'a mut Gfx,
    pub p: &'a P,
    pub text: &'a T,
    pub outlined: &'a O,
    pub s: f32,
}

struct Wheel<'a> {
    m: &'a Match,
    f: &'a Fighter,
    side: usize,
    at: (f32, f32),
    picked: WheelOption,
    color: Color,
    motion: Motion,
}

fn place(side: usize) -> (f32, f32) {
    (
        if side == 0 {
            BASE_W * SIDE_X
        } else {
            BASE_W * (1.0 - SIDE_X)
        },
        CENTER_Y,
    )
}

impl<
        P: Fn(f32, f32) -> Vec2,
        T: Fn(&str, f32, f32, f32, Color, Align, bool),
        O: Fn(&str, f32, f32, f32, Color, Align),
    > Pen<'_, P, T, O>
{
    fn backdrop(&self, w: &Wheel) {
        let (center, s, open) = ((self.p)(w.at.0, w.at.1), self.s, w.motion.open);
        haze(center, (EDGE + 14.0) * s * open, INK, 0.94);
        poly::circle(center, (CORE + 3.5) * s * open, INK);
        spark(
            center,
            46.0 * s * open,
            w.color,
            0.3 + 0.05 * (w.motion.clock * 3.0).sin(),
        );
        info::emblem(
            w.f,
            w.picked.choice,
            center,
            [EMBLEM, EDGE].map(|r| r * s * open),
            w.motion.clock,
        );
        let rim = poly::lerp_c(w.color, WHITE, 0.25);
        poly::ring(center, EDGE * s * open, 0.5 * s, poly::with_a(rim, 0.5));
        for tick in 0..36 {
            let turn = w.motion.clock * 0.18 + tick as f32 * TAU / 36.0;
            let (long, alpha) = if tick % 3 == 0 {
                (2.6, 0.75)
            } else {
                (1.2, 0.35)
            };
            let at = |r: f32| center + Vec2::from_angle(turn) * r * s * open;
            let (a, b) = (at(EDGE - long), at(EDGE));
            draw_line(a.x, a.y, b.x, b.y, 0.6 * s, poly::with_a(rim, alpha));
        }
        for wing in 0..3 {
            let from = -w.motion.clock * 0.4 + wing as f32 * TAU / 3.0;
            arc(
                center,
                ((EDGE + 1.6) * s * open, (EDGE + 2.8) * s * open),
                from,
                from + 0.9,
                poly::with_a(w.color, 0.85),
            );
        }
        if w.f.wheel.latched {
            let left = 1.0 - w.f.wheel.time as f32 / LATCH_TICKS as f32;
            arc(
                center,
                ((EDGE + 4.2) * s, (EDGE + 5.6) * s),
                -FRAC_PI_2,
                -FRAC_PI_2 + TAU * left.clamp(0.01, 1.0),
                hex(GOLD),
            );
        }
    }

    fn links(&self, w: &Wheel, slots: usize) {
        let (center, s) = ((self.p)(w.at.0, w.at.1), self.s);
        for slot in 0..slots {
            let Some(option) = w.f.wheel_option(slot) else {
                continue;
            };
            let way = Vec2::from_angle(slot_angle(slot, slots).to_radians());
            let picked = slot == w.f.wheel.pick as usize;
            let color = info::color_of(w.f, option.choice);
            let (a, b) = (
                center + way * (CORE + 2.0) * s,
                center + way * (ORBIT - 10.0) * s * w.motion.open,
            );
            draw_line(
                a.x,
                a.y,
                b.x,
                b.y,
                if picked { 2.2 } else { 0.8 } * s,
                poly::with_a(color, if picked { 0.95 } else { 0.35 }),
            );
        }
        let aim = Vec2::from_angle(w.motion.aim);
        let side = vec2(-aim.y, aim.x);
        let (tip, base) = (
            center + aim * (CORE + 6.2) * s,
            center + aim * (CORE + 2.0) * s,
        );
        poly::solid(&[tip, base + side * 4.2 * s, base - side * 4.2 * s], WHITE);
    }

    fn core(&mut self, w: &Wheel) {
        let (center, s) = ((self.p)(w.at.0, w.at.1), self.s);
        let radius = CORE * s * w.motion.open;
        let disc = poly::regular(center, radius, poly::facets(radius), 0.0);
        poly::grad_v(
            &disc,
            poly::shade(w.color, 0.62),
            poly::shade(w.color, 0.16),
        );
        if let Some(bust) = Bust::of(self.g, w.m, w.f, w.picked.choice) {
            let (inside, mirror) = (radius - 0.6 * s, w.side == 1);
            if w.picked.reach != Reach::Locked {
                bust.draw_glow(
                    center,
                    inside,
                    mirror,
                    0.38 + 0.14 * (w.motion.clock * 6.0).sin(),
                );
            }
            bust.draw(center, inside, mirror, medallion::tone(w.picked.reach));
        }
        poly::ring(center, radius, 1.4 * s, poly::lerp_c(w.color, WHITE, 0.35));
        self.energy(w, center, radius);
    }

    fn energy(&self, w: &Wheel, center: Vec2, radius: f32) {
        let s = self.s;
        let (inner, outer) = (radius + 1.2 * s, radius + 2.8 * s);
        let full = w.f.power_max.max(1.0);
        let turn = |power: f32| -FRAC_PI_2 + TAU * (power / full).clamp(0.0, 1.0);
        arc(
            center,
            (inner, outer),
            -FRAC_PI_2,
            turn(full),
            Color::new(0.16, 0.2, 0.36, 0.95),
        );
        arc(
            center,
            (inner, outer),
            -FRAC_PI_2,
            turn(w.f.power),
            hex("#4cc3ff"),
        );
        if w.picked.reach == Reach::Ready && w.picked.cost > 0.0 {
            let blink = 0.65 + 0.35 * (w.motion.clock * 6.0).sin();
            arc(
                center,
                (inner, outer),
                turn(w.f.power - w.picked.cost),
                turn(w.f.power),
                poly::with_a(hex(GOLD), blink),
            );
        }
    }

    fn wheel(&mut self, m: &Match, f: &Fighter, side: usize) {
        let slots = f.wheel_slots();
        let Some(picked) = f.wheel_option(f.wheel.pick as usize) else {
            return;
        };
        let motion = motion::advance(side, f, slots);
        let w = Wheel {
            m,
            f,
            side,
            at: place(side),
            picked,
            color: info::color_of(f, picked.choice),
            motion,
        };
        self.backdrop(&w);
        self.links(&w, slots);
        for slot in (0..slots).filter(|&slot| slot != f.wheel.pick as usize) {
            self.medallion(&w, slot, slots);
        }
        self.core(&w);
        self.medallion(&w, f.wheel.pick as usize, slots);
        if w.motion.open > 0.9 {
            let plate = Plate {
                x: w.at.0,
                y: w.at.1 + EDGE + 7.0,
                color: w.color,
                s: self.s,
            };
            plate.draw(self.p, self.text, self.outlined, f, &picked);
        }
    }

    pub(super) fn draw(&mut self, m: &Match) {
        for side in 0..2 {
            let team = || m.roots().filter(move |f| f.side.min(1) == side);
            if let Some(f) = team().find(|f| f.wheel.open) {
                self.wheel(m, f, side);
            } else if let Some(f) = team().find(|f| f.wheel.denied > 0) {
                plate::refusal(self.outlined, place(side), f.wheel.denied);
            }
        }
    }
}
