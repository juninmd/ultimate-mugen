use super::bust::Bust;
use super::shapes::{arc, padlock, spark};
use super::{info, Pen, Wheel, GOLD, INK, ORBIT};
use crate::gfx::*;
use crate::poly;
use crate::ui::{hex, Align};
use std::f32::consts::{FRAC_PI_2, TAU};
use ume_engine::form_wheel::{slot_angle, Reach};

const RADIUS: f32 = 11.5;
const GROWTH: f32 = 2.6;
const COST_SIZE: f32 = 4.2;
const SMALLEST_FONT: f32 = 9.0;

pub(super) fn tone(reach: Reach) -> Color {
    match reach {
        Reach::Current | Reach::Ready => WHITE,
        Reach::Missing(_) => Color::new(0.82, 0.82, 0.88, 1.0),
        Reach::Locked => Color::new(0.24, 0.25, 0.36, 1.0),
    }
}

fn size_for(slots: usize) -> f32 {
    let room = TAU * ORBIT / slots.max(1) as f32 / 2.0 - 1.2;
    RADIUS.min(room)
}

impl<
        P: Fn(f32, f32) -> Vec2,
        T: Fn(&str, f32, f32, f32, Color, Align, bool),
        O: Fn(&str, f32, f32, f32, Color, Align),
    > Pen<'_, P, T, O>
{
    pub(super) fn medallion(&mut self, w: &Wheel, slot: usize, slots: usize) {
        let Some(option) = w.f.wheel_option(slot) else {
            return;
        };
        let (s, open, swell) = (self.s, w.motion.open, w.motion.swell(slot));
        let way = Vec2::from_angle(slot_angle(slot, slots).to_radians());
        let reach = ORBIT * open + swell * 1.5;
        let at = (w.at.0 + way.x * reach, w.at.1 + way.y * reach);
        let center = (self.p)(at.0, at.1);
        let radius = (size_for(slots) + GROWTH * swell) * s * open.clamp(0.0, 1.0);
        let color = info::color_of(w.f, option.choice);
        let usable = matches!(option.reach, Reach::Ready | Reach::Current);
        if swell > 0.02 {
            let pulse = 0.85 + 0.15 * (w.motion.clock * 5.0).sin();
            spark(center, radius * 2.1, color, 0.75 * swell * pulse);
        }
        poly::circle(center, radius + 1.6 * s, INK);
        let disc = poly::regular(center, radius, poly::facets(radius), 0.0);
        let light = if usable { 0.75 } else { 0.3 };
        poly::grad_v(
            &disc,
            poly::shade(color, light),
            poly::shade(color, light * 0.28),
        );
        if let Some(bust) = Bust::of(self.g, w.m, w.f, option.choice) {
            bust.draw(center, radius, w.side == 1, tone(option.reach));
        }
        let rim = poly::lerp_c(
            poly::with_a(color, if usable { 0.95 } else { 0.45 }),
            WHITE,
            swell * 0.9,
        );
        poly::ring(center, radius, (0.9 + 0.7 * swell) * s, rim);
        if let Reach::Missing(lack) = option.reach {
            let ready = 1.0 - lack / option.cost.max(1.0);
            arc(
                center,
                (radius - 0.5 * s, radius + 1.1 * s),
                -FRAC_PI_2,
                -FRAC_PI_2 + TAU * ready.clamp(0.0, 1.0),
                color,
            );
        }
        if open < 0.9 {
            return;
        }
        match option.reach {
            Reach::Locked => padlock(center, 6.6 * s, Color::new(0.86, 0.88, 1.0, 0.9)),
            Reach::Current => self.badge(at, radius / s, None),
            _ if option.cost > 0.0 => self.badge(at, radius / s, Some((option.cost, usable))),
            _ => {}
        }
    }

    fn badge(&self, at: (f32, f32), radius: f32, cost: Option<(f32, bool)>) {
        let (s, y) = (self.s, at.1 + radius - 1.4);
        let Some((cost, usable)) = cost else {
            let center = (self.p)(at.0, y + 0.6);
            poly::circle(center, 2.7 * s, INK);
            poly::circle(center, 1.7 * s, hex("#7dffb2"));
            return;
        };
        let label = format!("{cost:.0}");
        let size = COST_SIZE.max(SMALLEST_FONT / s);
        let (w, h) = (label.len() as f32 * size * 0.7 + 2.0, size + 1.0);
        let corner = (self.p)(at.0 - w / 2.0, y - h / 2.0);
        let plate = poly::chamfer(corner.x, corner.y, w * s, h * s, 1.6 * s);
        let ink = if usable { hex(GOLD) } else { hex("#ff9d8a") };
        poly::solid(&plate, INK);
        poly::outline(&plate, 0.45 * s, poly::with_a(ink, 0.8));
        (self.text)(
            &label,
            at.0,
            y + size * 0.36,
            size,
            ink,
            Align::Center,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_never_touch_however_many_forms_there_are() {
        for slots in 2..=9 {
            let gap = 2.0 * ORBIT * (TAU / slots as f32 / 2.0).sin();
            assert!(
                size_for(slots) * 2.0 <= gap + 0.01,
                "{slots} slots: {} in {gap}",
                size_for(slots) * 2.0
            );
        }
    }
}
