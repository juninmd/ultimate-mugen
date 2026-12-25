use crate::gfx::*;
use crate::session::dummy::DummyPlan;
use crate::ui::{hex, Align};
use std::cell::Cell;

pub(super) const BESIDE_INPUTS: f32 = 78.0;
const ROW_H: f32 = 6.8;

thread_local! {
    static BEST: Cell<(u32, i32, i32)> = Cell::new((0, 0, 0));
}

pub(super) fn reset() {
    BEST.with(|b| b.set((0, 0, 0)));
}

fn rows_for(best_hits: i32, tape: usize, recording: bool, infinite: bool) -> usize {
    1 + usize::from(infinite) + usize::from(best_hits > 0) + usize::from(recording || tape > 0)
}

fn plan_color(plan: DummyPlan) -> Color {
    match plan {
        DummyPlan::Stand | DummyPlan::Crouch | DummyPlan::Jump => hex("#ffcc33"),
        DummyPlan::Guard | DummyPlan::CrouchGuard => hex("#4aa3ff"),
        DummyPlan::Record => hex("#ff4757"),
        DummyPlan::Playback => hex("#2ed573"),
        DummyPlan::Learn => hex("#c084fc"),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    p: &P,
    text: &T,
    s: f32,
    w: f32,
    owner: u32,
    hits: i32,
    dmg: f32,
    plan: DummyPlan,
    infinite: bool,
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
    let rows = rows_for(best_hits, tape, recording, infinite);
    let (x, y) = (w - 68.0, 50.0);
    crate::hud_card::draw(
        &crate::hud_card::Card {
            at: p(x, y - 2.0),
            size: vec2(62.0, 4.2 + rows as f32 * ROW_H) * s,
            accent: super::side_color(1),
            alpha: 1.0,
        },
        0.5 * s,
    );
    let row_y = |row: usize| y + 5.6 + row as f32 * ROW_H;
    text(
        crate::i18n::tr3("BONECO", "DUMMY", "MUÑECO"),
        x + 4.0,
        row_y(0),
        4.2,
        Color::new(1.0, 1.0, 1.0, 0.72),
        Align::Left,
        false,
    );
    text(
        plan.hud_label(),
        x + 58.0,
        row_y(0),
        4.4,
        plan_color(plan),
        Align::Right,
        true,
    );
    let mut row = 1;
    if infinite {
        text(
            crate::i18n::tr3("INFINITO", "INFINITE", "INFINITO"),
            x + 4.0,
            row_y(row),
            4.6,
            hex("#3ddc97"),
            Align::Left,
            true,
        );
        row += 1;
    }
    if best_hits > 0 {
        text(
            &format!("BEST {best_hits}H · {best_dmg}"),
            x + 4.0,
            row_y(row),
            5.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        row += 1;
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
            row_y(row),
            5.0,
            color,
            Align::Left,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::rows_for;

    #[test]
    fn the_dummy_badge_shows_even_without_best_or_tape() {
        assert_eq!(rows_for(0, 0, false, false), 1);
        assert_eq!(rows_for(7, 0, false, false), 2);
        assert_eq!(rows_for(0, 120, false, false), 2);
        assert_eq!(rows_for(7, 120, false, false), 3);
        assert_eq!(rows_for(0, 0, true, false), 2);
        assert_eq!(rows_for(7, 0, true, false), 3);
        assert_eq!(rows_for(0, 0, false, true), 2);
        assert_eq!(rows_for(7, 120, true, true), 4);
    }
}
