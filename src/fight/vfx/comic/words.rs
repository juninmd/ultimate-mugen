use crate::gfx::Color;
use crate::i18n::tr3;
use ume_engine::element::Element;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sound {
    Blow(Option<Element>),
    Break,
    Clash,
    Crash,
    Knockout,
    Power,
}

const GOLD: Color = Color::new(1.0, 0.8, 0.16, 1.0);
const RED: Color = Color::new(0.98, 0.27, 0.2, 1.0);

fn pick(among: [&'static str; 4], turn: usize) -> &'static str {
    among[turn % among.len()]
}

fn blow(turn: usize) -> &'static str {
    pick(
        [
            tr3("SOC!", "POW!", "¡PUM!"),
            tr3("PAF!", "BAM!", "¡PAF!"),
            tr3("TUM!", "WHAM!", "¡ZAS!"),
            tr3("POW!", "SMACK!", "¡POW!"),
        ],
        turn,
    )
}

pub(super) fn letters(sound: Sound, turn: usize) -> (&'static str, Color) {
    match sound {
        Sound::Blow(element) => match element.filter(|_| turn % 2 == 1) {
            Some(Element::Fire) => (
                tr3("FUOSH!", "FWOOM!", "¡FUOSH!"),
                Color::new(1.0, 0.5, 0.12, 1.0),
            ),
            Some(Element::Ice) => (
                tr3("CRIC!", "CRISH!", "¡CRIC!"),
                Color::new(0.55, 0.9, 1.0, 1.0),
            ),
            Some(Element::Lightning) => (
                tr3("BZZT!", "BZZT!", "¡BZZT!"),
                Color::new(1.0, 0.95, 0.3, 1.0),
            ),
            Some(Element::Water) => (
                tr3("SPLASH!", "SPLASH!", "¡SPLASH!"),
                Color::new(0.35, 0.72, 1.0, 1.0),
            ),
            Some(Element::Earth) => (
                tr3("BRUM!", "KRUNCH!", "¡BRUM!"),
                Color::new(0.93, 0.68, 0.36, 1.0),
            ),
            Some(Element::Wind) => (
                tr3("VUSH!", "WHOOSH!", "¡FIUUU!"),
                Color::new(0.6, 0.96, 0.78, 1.0),
            ),
            _ => (blow(turn), GOLD),
        },
        Sound::Break => (
            tr3("CRAC!", "CRACK!", "¡CRAC!"),
            Color::new(0.6, 0.86, 1.0, 1.0),
        ),
        Sound::Clash => (
            tr3("CLANG!", "CLANG!", "¡CLANG!"),
            Color::new(0.95, 0.96, 1.0, 1.0),
        ),
        Sound::Crash => (
            tr3("CRASH!", "CRASH!", "¡CRASH!"),
            Color::new(1.0, 0.66, 0.3, 1.0),
        ),
        Sound::Knockout => (tr3("CABUM!", "KABOOM!", "¡KABUM!"), RED),
        Sound::Power => (
            tr3("VRUUM!", "VOOOM!", "¡VRUUM!"),
            Color::new(0.82, 0.62, 1.0, 1.0),
        ),
    }
}
