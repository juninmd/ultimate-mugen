use crate::gfx::*;
use crate::ui::{hex, Align};
use std::cell::Cell;

pub(super) const BESIDE_INPUTS: f32 = 78.0;

thread_local! {
    static BEST: Cell<(u32, i32, i32)> = Cell::new((0, 0, 0));
}

pub(super) fn reset() {
    BEST.with(|b| b.set((0, 0, 0)));
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    p: &P,
    text: &T,
    s: f32,
    w: f32,
    owner: u32,
    hits: i32,
    dmg: f32,
) {
    let (mut best_owner, mut best_hits, mut best_dmg) = BEST.with(|b| b.get());
    if best_owner != owner {
        best_owner = owner;
        best_hits = 0;
        best_dmg = 0;
    }
    if hits >= 2 && (hits > best_hits || (hits == best_hits && dmg as i32 > best_dmg)) {
        best_hits = hits;
        best_dmg = dmg as i32;
    }
    BEST.with(|b| b.set((best_owner, best_hits, best_dmg)));
    let tape = crate::session::dummy_tape::len();
    let recording = crate::session::dummy_tape::is_recording();
    if best_hits == 0 && tape == 0 && !recording {
        return;
    }
    let (x, y) = (w - 68.0, 50.0);
    let rows = [best_hits > 0, recording || tape > 0].iter().filter(|shown| **shown).count() as f32;
    let tape_row = if best_hits > 0 { 13.8 } else { 7.0 };
    crate::hud_card::draw(
        &crate::hud_card::Card { at: p(x, y - 2.0), size: vec2(62.0, 4.4 + rows * 7.0) * s, accent: super::side_color(1), alpha: 1.0 },
        0.5 * s,
    );
    if best_hits > 0 {
        text(
            &format!("BEST {best_hits}H · {best_dmg}"),
            x + 4.0,
            y + 6.0,
            5.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
    }
    if recording || tape > 0 {
        let label = if recording { "REC" } else { "TAPE" };
        let color = if recording {
            hex("#ff4757")
        } else {
            hex("#2ed573")
        };
        text(
            &format!("{label} {:.1}s", tape as f32 / 60.0),
            x + 4.0,
            y + tape_row - 1.0,
            5.0,
            color,
            Align::Left,
            true,
        );
    }
}
