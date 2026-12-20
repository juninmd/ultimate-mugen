use super::*;
use crate::gamepad::{pad_bits, Btn};

const KINDS: [PadKind; 3] = [PadKind::Xbox, PadKind::PlayStation, PadKind::Generic];

fn label(kind: PadKind, bit: u32) -> &'static str {
    face(Glyphs::Pad(kind), &KeyMap::default(), bit).text
}

#[test]
fn the_buttons_shown_for_especial_and_super_are_the_ones_that_fire_them() {
    assert_eq!(pad_bits(0.0, 0.0, |b| b == Btn::Start), k::D2);
    assert_eq!(pad_bits(0.0, 0.0, |b| b == Btn::Start || b == Btn::Select), k::D2 | k::W);
    for kind in KINDS {
        let start = if kind == PadKind::PlayStation { "OPTIONS" } else { "MENU" };
        assert_eq!(label(kind, k::D2), start, "{kind:?} Especial is Start");
        assert_eq!(label(kind, k::W), "SELECT", "{kind:?} Super adds Select");
    }
}

#[test]
fn shoulder_buttons_are_never_listed_as_especial_or_super() {
    for kind in KINDS {
        for shoulder in ["L1", "L2", "LB", "LT"] {
            assert_ne!(label(kind, k::D2), shoulder);
            assert_ne!(label(kind, k::W), shoulder);
        }
    }
}
