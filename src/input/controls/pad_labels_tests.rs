use super::*;
use crate::gamepad::{pad_bits, Btn};

const KINDS: [PadKind; 3] = [PadKind::Xbox, PadKind::PlayStation, PadKind::Generic];

fn label(kind: PadKind, bit: u32) -> &'static str {
    face(Glyphs::Pad(kind), &KeyMap::default(), bit).text
}

#[test]
fn charge_guard_tag_and_taunt_show_the_real_buttons() {
    crate::i18n::set(crate::i18n::Lang::En);
    for (kind, charge, guard) in [
        (PadKind::Xbox, "RS", "LB"),
        (PadKind::PlayStation, "R3", "L1"),
        (PadKind::Generic, "RS", "LB"),
    ] {
        assert_eq!(label(kind, k::S), charge, "{kind:?} charge");
        assert_eq!(label(kind, k::GUARD), guard, "{kind:?} guard");
        assert_eq!(
            label(kind, k::TAG),
            "SELECT",
            "{kind:?} tag uses the awakening button"
        );
        assert_eq!(label(kind, k::TAUNT), "—", "{kind:?} has no taunt button");
    }
    let keys = KeyMap::default();
    assert_eq!(face(Glyphs::Touch, &keys, k::S).text, "KI");
    assert_eq!(face(Glyphs::Touch, &keys, k::GUARD).text, "GUARD");
    assert_eq!(face(Glyphs::Touch, &keys, k::TAG).text, "AWAKE");
    assert_eq!(face(Glyphs::Touch, &keys, k::TAUNT).text, "—");
    assert_eq!(face(Glyphs::Touch, &keys, k::X).text, "X");
    assert_eq!(face(Glyphs::Touch, &keys, k::Z).text, "Z");
}

#[test]
fn the_buttons_shown_for_especial_and_super_are_the_ones_that_fire_them() {
    assert_eq!(pad_bits(0.0, 0.0, |b| b == Btn::Start), k::D2);
    assert_eq!(
        pad_bits(0.0, 0.0, |b| b == Btn::Start || b == Btn::Select),
        k::D2 | k::W
    );
    for kind in KINDS {
        let start = if kind == PadKind::PlayStation {
            "OPTIONS"
        } else {
            "MENU"
        };
        assert_eq!(label(kind, k::D2), start, "{kind:?} Especial is Start");
        assert_eq!(label(kind, k::W), "SELECT", "{kind:?} Super adds Select");
    }
}
