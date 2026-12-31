use crate::gfx::*;
use crate::session::dummy::DummyPlan;
use crate::ui::{hex, Align};

pub(super) const BESIDE_INPUTS: f32 = 78.0;
pub(super) const EDGE: f32 = 6.0;
const ROW_H: f32 = 6.8;

fn rows_for(tape: usize, recording: bool, infinite: bool, show_speed: bool) -> usize {
    2 + usize::from(infinite) + usize::from(show_speed) + usize::from(recording || tape > 0)
}

fn plan_color(plan: DummyPlan) -> Color {
    match plan {
        DummyPlan::Stand | DummyPlan::Crouch | DummyPlan::Jump => hex("#ffcc33"),
        DummyPlan::Guard | DummyPlan::CrouchGuard | DummyPlan::GuardRandom => hex("#4aa3ff"),
        DummyPlan::Record => hex("#ff4757"),
        DummyPlan::Playback => hex("#2ed573"),
        DummyPlan::Learn => hex("#c084fc"),
    }
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    p: &P,
    text: &T,
    s: f32,
    w: f32,
    plan: DummyPlan,
    infinite: bool,
    speed_label: Option<&str>,
) {
    let tape = crate::session::dummy_tape::len();
    let recording = crate::session::dummy_tape::is_recording();
    let show_speed = speed_label.is_some();
    let rows = rows_for(tape, recording, infinite, show_speed);
    let (x, y) = (w - 62.0 - EDGE, 50.0);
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
    if let Some(label) = speed_label {
        text(
            crate::i18n::tr3("VELOCIDADE", "SPEED", "VELOCIDAD"),
            x + 4.0,
            row_y(row),
            4.2,
            Color::new(1.0, 1.0, 1.0, 0.72),
            Align::Left,
            false,
        );
        text(
            label,
            x + 58.0,
            row_y(row),
            4.6,
            hex("#ffcc33"),
            Align::Right,
            true,
        );
        row += 1;
    }
    text(
        crate::i18n::tr3(
            "F5 salva  F9 carrega  F6 vel.",
            "F5 save  F9 load  F6 speed",
            "F5 guarda  F9 carga  F6 vel.",
        ),
        x + 4.0,
        row_y(row),
        3.8,
        Color::new(1.0, 1.0, 1.0, 0.58),
        Align::Left,
        false,
    );
    row += 1;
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
    fn the_dummy_panel_counts_plan_infinite_and_tape_rows() {
        assert_eq!(rows_for(0, false, false, false), 2);
        assert_eq!(rows_for(0, false, true, false), 3);
        assert_eq!(rows_for(120, false, false, false), 3);
        assert_eq!(rows_for(0, true, false, false), 3);
        assert_eq!(rows_for(120, true, true, false), 4);
        assert_eq!(rows_for(0, false, false, true), 3);
        assert_eq!(rows_for(120, true, true, true), 5);
    }
}
