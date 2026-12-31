use super::{info, GOLD, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::{hex, Align};
use ume_engine::fighter::Fighter;
use ume_engine::form_wheel::{Reach, WheelOption};

const WIDTH: f32 = 112.0;
const NAME_SIZE: f32 = 9.0;
const GLYPH: f32 = 0.66;

pub(super) struct Plate {
    pub x: f32,
    pub y: f32,
    pub color: Color,
    pub s: f32,
}

fn fitted(text: &str, size: f32, room: f32) -> f32 {
    size.min(room / (text.chars().count().max(1) as f32 * GLYPH))
}

impl Plate {
    pub(super) fn draw(
        &self,
        p: &impl Fn(f32, f32) -> Vec2,
        text: &impl Fn(&str, f32, f32, f32, Color, Align, bool),
        outlined: &impl Fn(&str, f32, f32, f32, Color, Align),
        f: &Fighter,
        option: &WheelOption,
    ) {
        let bonus = info::bonus_of(f, option.choice);
        let height = if bonus.is_empty() { 18.0 } else { 23.5 };
        let corner = p(self.x - WIDTH / 2.0, self.y);
        let shape = poly::slanted(
            corner.x,
            corner.y,
            WIDTH * self.s,
            height * self.s,
            5.0 * self.s,
        );
        poly::grad_h(
            &shape,
            poly::with_a(poly::lerp_c(INK, self.color, 0.34), 0.95),
            poly::with_a(INK, 0.92),
        );
        let accent = p(self.x - WIDTH / 2.0, self.y + height - 1.1);
        poly::grad_h(
            &poly::slanted(
                accent.x,
                accent.y,
                WIDTH * self.s,
                1.1 * self.s,
                0.3 * self.s,
            ),
            self.color,
            poly::with_a(self.color, 0.0),
        );
        let name = info::name_of(f, option.choice).to_uppercase();
        text(
            &name,
            self.x,
            self.y + 9.0,
            fitted(&name, NAME_SIZE, WIDTH - 14.0),
            WHITE,
            Align::Center,
            true,
        );
        let note = match option.reach {
            Reach::Ready => hex(GOLD),
            Reach::Current => hex("#7dffb2"),
            _ => hex("#ff9d8a"),
        };
        text(
            &info::tag_of(f, option),
            self.x,
            self.y + 15.2,
            5.0,
            note,
            Align::Center,
            true,
        );
        text(
            &bonus,
            self.x,
            self.y + 20.8,
            fitted(&bonus, 4.4, WIDTH - 14.0),
            Color::new(0.86, 0.9, 1.0, 0.95),
            Align::Center,
            true,
        );
        let how = if f.wheel.latched {
            tr3(
                "DIREÇÃO E GOLPE CONFIRMA",
                "AIM, ATTACK CONFIRMS",
                "DIRECCIÓN Y GOLPE CONFIRMA",
            )
        } else {
            tr3("DIREÇÃO E SOLTE", "AIM AND RELEASE", "DIRECCIÓN Y SUELTA")
        };
        outlined(
            how,
            self.x,
            self.y + height + 7.0,
            4.6,
            WHITE,
            Align::Center,
        );
    }
}

pub(super) fn refusal(
    outlined: &impl Fn(&str, f32, f32, f32, Color, Align),
    at: (f32, f32),
    denied: u8,
) {
    let shake = if crate::tweaks::current().reduce_motion {
        0.0
    } else {
        (f32::from(denied) * 1.4).sin() * 2.0
    };
    let fade = (f32::from(denied) / 10.0).min(1.0);
    outlined(
        tr3(
            "ENERGIA INSUFICIENTE",
            "NOT ENOUGH ENERGY",
            "ENERGÍA INSUFICIENTE",
        ),
        at.0 + shake,
        at.1,
        7.0,
        Color::new(1.0, 0.45, 0.38, fade),
        Align::Center,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_shrinks_to_the_plate_and_a_short_one_keeps_its_size() {
        assert_eq!(fitted("BASE", NAME_SIZE, 98.0), NAME_SIZE);
        let long = "SOVEREIGN OF THE THOUSAND STORMS";
        assert!(fitted(long, NAME_SIZE, 98.0) * GLYPH * long.len() as f32 <= 98.1);
        assert_eq!(fitted("", 5.0, 98.0), 5.0);
    }
}
