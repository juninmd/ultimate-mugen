use super::{hash, spring_in};
use crate::gfx::*;
use crate::ui::{Align, Ui};

const LETTER_DELAY: f32 = 0.045;
const LETTER_LANDING: f32 = 0.22;

pub struct Sfx<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub slope: f32,
    pub fill: Color,
    pub edge: Color,
}

pub fn sfx(ui: &Ui, sound: &Sfx, t: f32) {
    let mut x = sound.x;
    for (i, letter) in sound.text.chars().enumerate() {
        let k = (t - i as f32 * LETTER_DELAY) / LETTER_LANDING;
        let glyph = letter.to_string();
        let size = sound.size * (0.9 + 0.28 * hash(i as f32 + 1.7));
        let wide = ui.measure(&glyph, size, true);
        if k > 0.0 {
            let y =
                sound.y + (x - sound.x) * sound.slope + (hash(i as f32 + 4.0) - 0.5) * size * 0.16;
            let grown = size * (2.0 - spring_in(k));
            let color = Color::new(
                sound.fill.r,
                sound.fill.g,
                sound.fill.b,
                sound.fill.a * k.min(1.0),
            );
            let edge = Color::new(
                sound.edge.r,
                sound.edge.g,
                sound.edge.b,
                sound.edge.a * k.min(1.0),
            );
            ui.text_bold(&glyph, x + wide / 2.0, y, grown, color, edge, Align::Center);
        }
        x += wide * 0.94;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Plain,
    Loud,
}

pub fn voice_of(word: &str) -> Voice {
    let letters = word.chars().filter(|c| c.is_alphabetic()).count();
    if letters >= 3 && (word.ends_with('!') || !word.chars().any(char::is_lowercase)) {
        Voice::Loud
    } else {
        Voice::Plain
    }
}

pub fn spoken_line(
    ui: &Ui,
    line: &str,
    (x, y): (f32, f32),
    size: f32,
    (plain, loud): (Color, Color),
    shake: f32,
) {
    let mut at = x;
    let gap = ui.measure("a a", size, false) - ui.measure("aa", size, false);
    for (i, word) in line.split(' ').enumerate() {
        if voice_of(word) == Voice::Loud {
            let (dx, dy) = (
                (shake * 53.0 + i as f32).sin() * 1.4,
                (shake * 71.0 + i as f32 * 2.0).cos() * 1.4,
            );
            ui.text(word, at + dx, y + dy, size, loud, Align::Left, true);
            at += ui.measure(word, size, true) + gap;
        } else {
            ui.text(word, at, y, size, plain, Align::Left, false);
            at += ui.measure(word, size, false) + gap;
        }
    }
}

pub fn spoken_width(ui: &Ui, line: &str, size: f32) -> f32 {
    let gap = ui.measure("a a", size, false) - ui.measure("aa", size, false);
    let words = line
        .split(' ')
        .map(|word| ui.measure(word, size, voice_of(word) == Voice::Loud));
    words.map(|w| w + gap).sum::<f32>() - gap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_capitals_and_exclamations_are_shouted() {
        for word in ["ECLIPSE", "ABSOLUTO!", "«NÃO»", "ESPÍRITO,", "agora!"] {
            assert_eq!(voice_of(word), Voice::Loud, "{word}");
        }
        for word in ["Eclipse", "A", "É", "—", "...", "II", "123456", ""] {
            assert_eq!(voice_of(word), Voice::Plain, "{word}");
        }
    }
}
