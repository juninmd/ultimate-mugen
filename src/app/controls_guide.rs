use crate::controls::Glyphs;
use crate::i18n::{t, tr3};
use crate::ui::{alpha, hex, Face, FaceShape, Ui};
use ume_engine::input::k;

pub(super) const PUNCH: [u32; 3] = [k::X, k::Y, k::Z];
pub(super) const KICK: [u32; 3] = [k::A, k::B, k::C];
const SUPER_TOUCH: [u32; 1] = [k::W];
const PANEL_H: f32 = 484.0;
const START_OFFSET: f32 = 20.0;
const ROW_H: f32 = 36.0;
const ATTACK_H: f32 = 48.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum RowKind {
    Move,
    Glyphs,
    Pause,
}

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub label: &'static str,
    pub kind: RowKind,
    pub bits: &'static [u32],
    pub sep: &'static str,
    pub captions: [&'static str; 3],
    pub height: f32,
}

pub(super) fn rows() -> Vec<Row> {
    let variants = [
        tr3("Fraco", "Light", "Suave"),
        tr3("Forte", "Heavy", "Fuerte"),
        tr3("3º", "3rd", "3º"),
    ];
    let flat = |label, kind, bits, sep| Row {
        label,
        kind,
        bits,
        sep,
        captions: [""; 3],
        height: ROW_H,
    };
    vec![
        flat(t("controls.move"), RowKind::Move, &[], ""),
        Row {
            label: t("controls.punch"),
            kind: RowKind::Glyphs,
            bits: &PUNCH,
            sep: " ",
            captions: variants,
            height: ATTACK_H,
        },
        Row {
            label: t("controls.kick"),
            kind: RowKind::Glyphs,
            bits: &KICK,
            sep: " ",
            captions: variants,
            height: ATTACK_H,
        },
        flat(t("controls.special"), RowKind::Glyphs, &[k::D2], ""),
        flat(t("controls.super"), RowKind::Glyphs, &[k::D2, k::W], "+"),
        flat(t("controls.awaken"), RowKind::Glyphs, &[k::T], ""),
        flat(
            tr3("Defender", "Guard", "Defender"),
            RowKind::Glyphs,
            &[k::GUARD],
            "",
        ),
        flat(
            tr3("Carregar / Rush", "Charge / Rush", "Cargar / Rush"),
            RowKind::Glyphs,
            &[k::S],
            "",
        ),
        flat(
            tr3("Troca (Tag)", "Tag (Switch)", "Cambio (Tag)"),
            RowKind::Glyphs,
            &[k::TAG],
            "",
        ),
        flat(
            tr3("Provocar", "Taunt", "Provocar"),
            RowKind::Glyphs,
            &[k::TAUNT],
            "",
        ),
        flat(t("controls.pause"), RowKind::Pause, &[], ""),
    ]
}

pub(super) fn visible_bits<'a>(g: Glyphs, bits: &'a [u32]) -> &'a [u32] {
    if g == Glyphs::Touch && bits.contains(&k::W) {
        &SUPER_TOUCH
    } else {
        bits
    }
}

pub(super) fn cell_hot(g: Glyphs, bit: u32, held: u32) -> bool {
    match (g, bit) {
        (Glyphs::Keyboard, _) => held & bit != 0,
        (_, k::TAG) => held & (k::T | k::TAG) != 0,
        (Glyphs::Pad(_), k::GUARD) => held & (k::GUARD | k::SLOT1) != 0,
        _ => held & bit != 0,
    }
}

pub(super) fn row_hot(row: &Row, g: Glyphs, held: u32) -> bool {
    match row.kind {
        RowKind::Move => held & (k::U | k::D | k::L | k::R) != 0,
        RowKind::Pause => false,
        RowKind::Glyphs => visible_bits(g, row.bits)
            .iter()
            .any(|b| cell_hot(g, *b, held)),
    }
}

pub(super) fn face_width(ui: &Ui, f: &Face, size: f32) -> f32 {
    match f.shape {
        FaceShape::Round => size,
        _ => (ui.measure(f.text, size * 0.62, true) + size * 0.6).max(size),
    }
}

pub(super) fn draw_face(ui: &Ui, mut f: Face, x: f32, baseline: f32, size: f32, hot: bool) -> f32 {
    if hot {
        f.color = hex("#ffcc33");
    }
    let w = ui.face(f, x, baseline, size);
    if hot {
        let pulse = 0.55 + 0.45 * (ui.t * 6.0).sin();
        let accent = alpha(hex("#ffcc33"), 0.45 + 0.55 * pulse);
        ui.rect_lines(
            x - 3.0,
            baseline - size - 3.0,
            w + 6.0,
            size + 6.0,
            2.0,
            accent,
        );
        ui.rect(x - 3.0, baseline + 2.0, w + 6.0, 3.0, accent);
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gamepad::PadKind;

    #[test]
    fn all_six_attack_buttons_are_listed_with_their_names() {
        crate::i18n::set(crate::i18n::Lang::En);
        let rows = rows();
        let punch = rows.iter().find(|r| r.bits == PUNCH).unwrap();
        assert_eq!(punch.bits, &[k::X, k::Y, k::Z]);
        assert_eq!(punch.captions, ["Light", "Heavy", "3rd"]);
        let kick = rows.iter().find(|r| r.bits == KICK).unwrap();
        assert_eq!(kick.bits, &[k::A, k::B, k::C]);
        assert_eq!(kick.captions, ["Light", "Heavy", "3rd"]);
    }

    #[test]
    fn guard_charge_tag_taunt_and_pause_have_rows() {
        let rows = rows();
        for bit in [k::GUARD, k::S, k::TAG, k::TAUNT, k::D2, k::W, k::T] {
            assert!(
                rows.iter().any(|r| r.bits.contains(&bit)),
                "missing row for bit {bit:#x}"
            );
        }
        assert!(rows.iter().any(|r| r.kind == RowKind::Pause));
        assert!(rows.iter().any(|r| r.kind == RowKind::Move));
    }

    #[test]
    fn the_live_tester_matches_pressed_bits_per_device() {
        assert!(cell_hot(Glyphs::Keyboard, k::X, k::X));
        assert!(!cell_hot(Glyphs::Keyboard, k::X, k::Y));
        assert!(cell_hot(Glyphs::Touch, k::S, k::S));
        assert!(cell_hot(Glyphs::Touch, k::TAG, k::T));
        assert!(cell_hot(Glyphs::Pad(PadKind::Xbox), k::GUARD, k::SLOT1));
        assert!(cell_hot(Glyphs::Touch, k::GUARD, k::GUARD));
        assert!(!cell_hot(Glyphs::Pad(PadKind::Xbox), k::TAUNT, k::T));
        assert_eq!(visible_bits(Glyphs::Touch, &[k::D2, k::W]), &[k::W]);
        assert_eq!(
            visible_bits(Glyphs::Keyboard, &[k::D2, k::W]),
            &[k::D2, k::W]
        );
    }

    #[test]
    fn every_row_fits_inside_the_guide_panel() {
        let total: f32 = rows().iter().map(|r| r.height).sum();
        assert!(START_OFFSET + total <= PANEL_H, "rows need {total} px");
    }
}
