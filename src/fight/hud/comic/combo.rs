use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::Panel;
use crate::comic::{burst, FELT, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly::{lerp_c, with_a};
use crate::ui::{Align, Ui};

const SETTLED: f32 = 9.0;
const LONGEST: f32 = 15.0;
const COOL: Color = Color::new(1.0, 0.86, 0.34, 1.0);
const HOT: Color = Color::new(1.0, 0.3, 0.26, 1.0);
const PLAIN: f32 = 54.0;
const HUGE: f32 = 84.0;

pub(in crate::fight::hud) struct Combo {
    pub hits: i32,
    pub damage: f32,
    pub worth: Option<i32>,
    pub countered: bool,
    pub pop: f32,
    pub seen: f32,
}

fn heat(hits: i32) -> f32 {
    ((hits - 2) as f32 / (LONGEST - 2.0)).clamp(0.0, 1.0)
}

fn figure(hits: i32) -> (f32, Color) {
    (
        PLAIN + (HUGE - PLAIN) * heat(hits),
        lerp_c(COOL, HOT, heat(hits)),
    )
}

pub(in crate::fight::hud) fn draw(ui: &Ui, (edge, top): (f32, f32), side: usize, combo: &Combo) {
    let (size, fill) = figure(combo.hits);
    let (size, seen) = (size * (1.0 + 0.32 * combo.pop * combo.pop), combo.seen);
    let letter = |text: &str, along: f32, y: f32, size: f32, color: Color| {
        let wide = ui.measure(text, size, true) * 0.97;
        let x = if side == 0 {
            edge + along
        } else {
            edge - along - wide
        };
        sfx(
            ui,
            &Sfx {
                text,
                x,
                y,
                size,
                slope: -0.03,
                fill: with_a(color, seen),
                edge: with_a(INK, seen),
            },
            SETTLED,
        );
        wide
    };
    let toward = if side == 0 { 1.0 } else { -1.0 };
    let count = combo.hits.to_string();
    let half = ui.measure(&count, size, true) * 0.5;
    burst::splash(
        ui,
        (edge + toward * (half + 6.0), top + size * 0.62),
        (half + 34.0, size * 0.68),
        with_a(fill, 0.34 * seen),
    );
    let wide = letter(&count, 4.0, top + size, size, fill);
    letter(
        tr3("ACERTOS", "HITS", "GOLPES"),
        wide + 14.0,
        top + size * 0.94,
        24.0,
        FELT,
    );
    let mut line = format!("{} {}", combo.damage as i32, tr3("DANO", "DMG", "DAÑO"));
    if let Some(worth) = combo.worth {
        line.push_str(&format!(" · {worth}%"));
    }
    let long = ui.measure(&line, 15.0, true) + 26.0;
    let middle = edge + toward * (long * 0.5 + 2.0);
    let y = top + size + 12.0;
    Panel::strip(ui, (middle, y), (long * 0.5, 24.0), with_a(fill, seen));
    ui.text(
        &line,
        middle,
        y + 17.5,
        15.0,
        with_a(INK, seen),
        Align::Center,
        true,
    );
    let mut y = y + 58.0;
    if combo.countered {
        letter("COUNTER!", 4.0, y, 24.0, HOT);
        y += 30.0;
    }
    if let Some(tier) = super::super::combo_tier::rating(combo.hits, 1.0) {
        letter(tier.title, 4.0, y, 26.0, tier.color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_combo_is_drawn_bigger_and_hotter_up_to_a_limit() {
        let (short, long) = (figure(2), figure(12));
        assert!(long.0 > short.0 && long.1.g < short.1.g);
        assert_eq!(figure(15).0, figure(400).0);
        assert_eq!(figure(400).0, HUGE);
    }
}
