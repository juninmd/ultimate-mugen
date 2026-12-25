use super::palette::side_color;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::{hex, Align};
use std::f32::consts::{FRAC_PI_2, TAU};
use ume_engine::fighter::Fighter;
use ume_engine::form_wheel::{slot_angle, Choice, Reach, WheelOption, LATCH_TICKS};
use ume_engine::matchs::{Match, BASE_W};

const INNER: f32 = 17.0;
const OUTER: f32 = 46.0;
const CENTER_Y: f32 = 122.0;
const SIDE_X: f32 = 0.145;
const GAP: f32 = 0.035;
const OPENING_TICKS: f32 = 7.0;
const NAMED_SLOTS: usize = 5;
const NUMERALS: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];
const FALLBACKS: [&str; 4] = ["#ffc53d", "#ff5a3c", "#58b7ff", "#c77dff"];

fn color_of(f: &Fighter, choice: Choice) -> Color {
    match choice {
        Choice::Form(0) => hex("#8a93b8"),
        Choice::Form(form) => {
            let index = form as usize - 1;
            f.base_def.forms.get(index).and_then(|info| info.look).map_or(hex(FALLBACKS[index % FALLBACKS.len()]), |look| {
                let [r, g, b] = look.color;
                Color::from_rgba(r, g, b, 255)
            })
        }
        Choice::Potential => hex("#35e0c0"),
        Choice::Fury => hex("#ff3d2e"),
    }
}

fn name_of(f: &Fighter, choice: Choice) -> String {
    match choice {
        Choice::Form(0) => tr3("Base", "Base", "Base").into(),
        Choice::Form(form) => match f.base_def.forms.get(form as usize - 1) {
            Some(info) if !info.name.is_empty() => crate::i18n::fighter_lines::shown(&info.name).into(),
            _ => tr3("Despertar", "Awakening", "Despertar").into(),
        },
        Choice::Potential => tr3("Potencial", "Potential", "Potencial").into(),
        Choice::Fury => tr3("Fúria", "Fury", "Furia").into(),
    }
}

fn tag_of(f: &Fighter, option: &WheelOption) -> String {
    match option.reach {
        Reach::Current => tr3("ATUAL", "CURRENT", "ACTUAL").into(),
        Reach::Ready if option.cost <= 0.0 => tr3("GRÁTIS", "FREE", "GRATIS").into(),
        Reach::Ready => format!("{:.0} KI", option.cost),
        Reach::Missing(lack) => format!("{} {:.0}", tr3("FALTAM", "NEEDS", "FALTAN"), lack.ceil()),
        Reach::Locked if spent(f, option.choice) => tr3("USADO", "USED", "USADO").into(),
        Reach::Locked => tr3("BLOQUEADO", "LOCKED", "BLOQUEADO").into(),
    }
}

fn spent(f: &Fighter, choice: Choice) -> bool {
    match choice {
        Choice::Potential => f.potential.potential_used,
        Choice::Fury => f.potential.fury_used,
        Choice::Form(_) => false,
    }
}

fn two_lines(name: &str) -> (String, String) {
    let words: Vec<&str> = name.split_whitespace().collect();
    if words.len() < 2 || name.chars().count() < 9 {
        return (name.to_string(), String::new());
    }
    let cut = (1..words.len()).min_by_key(|&cut| words[..cut].join(" ").chars().count().abs_diff(words[cut..].join(" ").chars().count())).unwrap_or(1);
    (words[..cut].join(" "), words[cut..].join(" "))
}

fn wedge(center: Vec2, radii: (f32, f32), from: f32, to: f32, color: Color) {
    let steps = (poly::facets(radii.1) as f32 * (to - from) / TAU).ceil().max(3.0) as usize;
    let at = |step: usize| {
        let turn = from + (to - from) * step as f32 / steps as f32;
        vec2(turn.cos(), turn.sin())
    };
    for step in 0..steps {
        let (a, b) = (at(step), at(step + 1));
        poly::solid(&[center + a * radii.1, center + b * radii.1, center + b * radii.0, center + a * radii.0], color);
    }
}

pub(super) struct Pen<'a, P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool), O: Fn(&str, f32, f32, f32, Color, Align)> {
    pub p: &'a P,
    pub text: &'a T,
    pub outlined: &'a O,
    pub s: f32,
    pub gt: f32,
}

impl<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool), O: Fn(&str, f32, f32, f32, Color, Align)> Pen<'_, P, T, O> {
    fn slot(&self, f: &Fighter, slot: usize, slots: usize, at: (f32, f32), grow: f32) {
        let Some(option) = f.wheel_option(slot) else { return };
        let (center, picked) = ((self.p)(at.0, at.1), f.wheel.pick as usize == slot);
        let half = TAU / slots as f32 / 2.0;
        let middle = slot_angle(slot, slots).to_radians();
        let (from, to) = (middle - half + GAP, middle + half - GAP);
        let color = color_of(f, option.choice);
        let open = matches!(option.reach, Reach::Ready | Reach::Current);
        let outer = (if picked { OUTER + 4.0 } else { OUTER }) * grow;
        let radii = (INNER * grow * self.s, outer * self.s);
        let pulse = 0.82 + 0.18 * (self.gt * 7.0).sin();
        wedge(center, radii, from, to, poly::with_a(poly::shade(color, if open { 0.42 } else { 0.16 }), 0.93));
        let fill = match option.reach {
            Reach::Missing(lack) => (1.0 - lack / option.cost.max(1.0)).clamp(0.0, 1.0),
            Reach::Locked => 0.0,
            _ => 1.0,
        };
        let strength = if picked && open { 0.75 * pulse } else if open { 0.36 } else { 0.22 };
        wedge(center, (radii.0, radii.0 + (radii.1 - radii.0) * fill), from, to, poly::with_a(color, strength));
        let rim = if picked { WHITE } else { poly::with_a(color, if open { 0.95 } else { 0.4 }) };
        wedge(center, (radii.1 - 1.3 * self.s, radii.1), from, to, rim);
        if grow < 1.0 {
            return;
        }
        let reach = (INNER + outer) / 2.0;
        let (x, y) = (at.0 + middle.cos() * reach, at.1 + middle.sin() * reach);
        let ink = if open { WHITE } else { Color::new(1.0, 1.0, 1.0, 0.62) };
        let write = |line: &str, dy: f32, size: f32, ink: Color| (self.text)(line, x, y + dy, size, ink, Align::Center, true);
        if slots > NAMED_SLOTS {
            let mark = match option.choice {
                Choice::Form(0) => "0",
                Choice::Form(form) => NUMERALS[(form as usize - 1).min(NUMERALS.len() - 1)],
                Choice::Potential => "P",
                Choice::Fury => "F",
            };
            return write(mark, 2.4, 8.0, ink);
        }
        let (first, second) = two_lines(&name_of(f, option.choice).to_uppercase());
        let lift = if second.is_empty() { 0.0 } else { 4.6 };
        write(&first, -lift, 4.3, ink);
        write(&second, 0.0, 4.3, ink);
        let note = if open { hex("#ffe27a") } else { hex("#ff9d8a") };
        write(&tag_of(f, &option), 5.4, 3.7, note);
    }

    fn wheel(&self, f: &Fighter, side: usize) {
        let at = (if side == 0 { BASE_W * SIDE_X } else { BASE_W * (1.0 - SIDE_X) }, CENTER_Y);
        let slots = f.wheel_slots();
        let grow = (f.wheel.time as f32 / OPENING_TICKS).clamp(0.35, 1.0);
        let center = (self.p)(at.0, at.1);
        poly::circle(center, (OUTER + 7.0) * grow * self.s, Color::new(0.03, 0.02, 0.09, 0.9));
        for slot in 0..slots {
            self.slot(f, slot, slots, at, grow);
        }
        poly::circle(center, (INNER - 1.5) * grow * self.s, Color::new(0.05, 0.04, 0.13, 0.97));
        poly::ring(center, (INNER - 1.5) * grow * self.s, 0.9 * self.s, side_color(side));
        if grow < 1.0 {
            return;
        }
        (self.text)(&format!("{:.0}", f.power), at.0, at.1 + 1.6, 7.6, WHITE, Align::Center, true);
        (self.text)("KI", at.0, at.1 + 7.4, 4.2, hex("#7fd4ff"), Align::Center, true);
        if f.wheel.latched {
            let left = 1.0 - f.wheel.time as f32 / LATCH_TICKS as f32;
            wedge(center, ((INNER - 3.4) * self.s, (INNER - 2.2) * self.s), -FRAC_PI_2, -FRAC_PI_2 + TAU * left.clamp(0.01, 1.0), hex("#ffe27a"));
        }
        let picked = f.wheel_option(f.wheel.pick as usize);
        let title = picked.map(|option| if slots > NAMED_SLOTS { format!("{} · {}", name_of(f, option.choice).to_uppercase(), tag_of(f, &option)) } else { String::new() });
        (self.outlined)(&title.unwrap_or_default(), at.0, at.1 - OUTER - 9.0, 5.6, WHITE, Align::Center);
        let how = if f.wheel.latched { tr3("DIREÇÃO E GOLPE CONFIRMA", "AIM, ATTACK CONFIRMS", "DIRECCIÓN Y GOLPE CONFIRMA") } else { tr3("DIREÇÃO E SOLTE", "AIM AND RELEASE", "DIRECCIÓN Y SUELTA") };
        (self.outlined)(how, at.0, at.1 + OUTER + 13.0, 4.8, WHITE, Align::Center);
    }

    fn refusal(&self, f: &Fighter, side: usize) {
        let x = if side == 0 { BASE_W * SIDE_X } else { BASE_W * (1.0 - SIDE_X) };
        let shake = (f32::from(f.wheel.denied) * 1.4).sin() * 2.0;
        let fade = (f32::from(f.wheel.denied) / 10.0).min(1.0);
        (self.outlined)(tr3("ENERGIA INSUFICIENTE", "NOT ENOUGH ENERGY", "ENERGÍA INSUFICIENTE"), x + shake, CENTER_Y, 7.0, Color::new(1.0, 0.45, 0.38, fade), Align::Center);
    }

    pub(super) fn draw(&self, m: &Match) {
        for side in 0..2 {
            let team = || m.roots().filter(move |f| f.side.min(1) == side);
            if let Some(f) = team().find(|f| f.wheel.open) {
                self.wheel(f, side);
            } else if let Some(f) = team().find(|f| f.wheel.denied > 0) {
                self.refusal(f, side);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::two_lines;

    #[test]
    fn long_form_names_break_near_the_middle() {
        assert_eq!(two_lines("SUPER SAIYAJIN 5"), ("SUPER".into(), "SAIYAJIN 5".into()));
        assert_eq!(two_lines("BASE"), ("BASE".into(), String::new()));
    }
}
