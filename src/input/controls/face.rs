use super::{touch, Glyphs};
use crate::gamepad::PadKind;
use crate::keybinds::{self, KeyMap};
use crate::ui::{hex, Face, Mark};
use ume_engine::input::k;

pub fn face(g: Glyphs, keys: &KeyMap, bit: u32) -> Face {
    let blue = hex("#3a8cff");
    let red = hex("#ff4d6d");
    let dark = hex("#3b3552");
    let punch = bit & (k::X | k::Y | k::Z) != 0;
    match g {
        Glyphs::Touch => {
            let color = if punch {
                blue
            } else if bit & (k::A | k::B | k::C) != 0 {
                red
            } else {
                hex("#ffb703")
            };
            Face::chip(touch::label(bit), color)
        }
        Glyphs::Keyboard => {
            let i = keybinds::ACTIONS.iter().position(|a| a.1 == bit);
            Face::key(
                i.map(|i| keybinds::label(keys.slots[0][i]))
                    .unwrap_or("Esc"),
            )
        }
        Glyphs::Pad(PadKind::PlayStation) => match bit {
            k::X => Face::mark(Mark::Square, hex("#ff7ac8")),
            k::Y => Face::mark(Mark::Triangle, hex("#3ddc97")),
            k::A => Face::mark(Mark::Cross, hex("#7aa7ff")),
            k::B => Face::mark(Mark::Circle, hex("#ff5a6e")),
            k::Z => Face::chip("R1", dark),
            k::C => Face::chip("R2", dark),
            k::D2 => Face::chip("OPTIONS", dark),
            k::W => Face::chip("SELECT", dark),
            k::T => Face::chip("SELECT", dark),
            k::S => Face::chip("R3", dark),
            k::GUARD => Face::chip("L1", dark),
            k::TAG => Face::chip("SELECT", dark),
            k::TAUNT => Face::chip("—", dark),
            _ => Face::chip("OPTIONS", dark),
        },
        Glyphs::Pad(_) => match bit {
            k::X => Face::round("X", hex("#2f7bff")),
            k::Y => Face::round("Y", hex("#f5c400")),
            k::A => Face::round("A", hex("#3cb043")),
            k::B => Face::round("B", hex("#e53935")),
            k::Z => Face::chip("RB", dark),
            k::C => Face::chip("RT", dark),
            k::D2 => Face::chip("MENU", dark),
            k::W => Face::chip("SELECT", dark),
            k::T => Face::chip("SELECT", dark),
            k::S => Face::chip("RS", dark),
            k::GUARD => Face::chip("LB", dark),
            k::TAG => Face::chip("SELECT", dark),
            k::TAUNT => Face::chip("—", dark),
            _ => Face::chip("MENU", dark),
        },
    }
}
