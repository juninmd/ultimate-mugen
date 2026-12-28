use super::training_stats::{ComboValue, TrainingStats};
use crate::gfx::*;
use crate::ui::{hex, Align};

const WIDTH: f32 = 152.0;
const HEIGHT: f32 = 33.0;

fn combo_text(value: ComboValue) -> String {
    if value.hits < 2 {
        return "—".to_string();
    }
    format!(
        "{} {} · {} {}",
        value.hits,
        crate::i18n::tr3("ACERTOS", "HITS", "GOLPES"),
        value.shown_damage(),
        crate::i18n::tr3("DANO", "DMG", "DAÑO"),
    )
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    stats: &TrainingStats,
    p: &P,
    text: &T,
    s: f32,
    w: f32,
) {
    let (x, y) = (w - WIDTH - super::training_panel::EDGE, 128.0);
    crate::hud_card::draw(
        &crate::hud_card::Card {
            at: p(x, y),
            size: vec2(WIDTH, HEIGHT) * s,
            accent: super::side_color(0),
            alpha: 0.95,
        },
        0.5 * s,
    );
    text(
        crate::i18n::tr3("SEUS COMBOS", "YOUR COMBOS", "TUS COMBOS"),
        x + 6.0,
        y + 9.5,
        4.8,
        Color::new(1.0, 1.0, 1.0, 0.88),
        Align::Left,
        true,
    );
    let row = |label: &str, value: &str, color: Color, row_y: f32| {
        text(label, x + 6.0, row_y, 4.4, color, Align::Left, false);
        text(
            value,
            x + WIDTH - 6.0,
            row_y,
            4.8,
            Color::new(1.0, 1.0, 1.0, 0.95),
            Align::Right,
            true,
        );
    };
    row(
        crate::i18n::tr3("COMBO ATUAL", "CURRENT COMBO", "COMBO ACTUAL"),
        &combo_text(stats.current),
        hex("#8de8ff"),
        y + 19.0,
    );
    row(
        crate::i18n::tr3("MAIOR COMBO", "BEST COMBO", "MEJOR COMBO"),
        &combo_text(stats.best),
        hex("#ffcc33"),
        y + 28.0,
    );
}
