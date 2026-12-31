use super::rating::Rating;
use super::*;
use crate::i18n::tr3;
use crate::poly;

const INK: &str = "#0b0714";

pub(super) fn tone(value: f32) -> Color {
    hex(match value.round() as i32 {
        80.. => "#35c767",
        70..=79 => "#b4dc3f",
        60..=69 => "#f6cd3a",
        50..=59 => "#f7943a",
        _ => "#ff6b6b",
    })
}

pub(super) fn long_names() -> [&'static str; 4] {
    [
        tr3("FORÇA", "STRENGTH", "FUERZA"),
        tr3("VIDA", "LIFE", "VIDA"),
        tr3("VELOCIDADE", "SPEED", "VELOCIDAD"),
        tr3("PODER", "POWER", "PODER"),
    ]
}

pub(super) fn short_names() -> [&'static str; 4] {
    [
        "select.stat_force",
        "select.stat_life",
        "select.stat_speed",
        "select.stat_power",
    ]
    .map(crate::i18n::t)
}

impl App {
    pub(super) fn rating_box(&self, (x, y, w, h): (f32, f32, f32, f32), value: f32, a: f32) {
        let color = tone(value);
        let shape: Vec<Vec2> = poly::chamfer(x, y, w, h, h * 0.2)
            .iter()
            .map(|p| self.sp(p.x, p.y))
            .collect();
        poly::grad_v(&shape, alpha(color, a), alpha(poly::shade(color, 0.72), a));
        let size = h * 0.74;
        self.ui.text(
            &format!("{value:.0}"),
            x + w / 2.0,
            y + h / 2.0 + size * 0.36,
            size,
            alpha(hex(INK), a),
            Align::Center,
            true,
        );
    }

    pub(super) fn rating_strip(&self, x: f32, y: f32, w: f32, i: usize) {
        let rating = self.rating(i);
        let step = (w - 74.0) / 4.0;
        self.rating_box((x, y, 58.0, 40.0), rating.overall(), 1.0);
        for (k, (name, value)) in short_names().iter().zip(rating.rows()).enumerate() {
            let left = x + 74.0 + k as f32 * step;
            self.ui.text(
                &format!("{value:.0}"),
                left,
                y + 21.0,
                23.0,
                tone(value),
                Align::Left,
                true,
            );
            let gap = self.ui.measure("88", 23.0, true) + 5.0;
            self.ui.text(
                name,
                left + gap,
                y + 20.0,
                13.0,
                alpha(WHITE, 0.75),
                Align::Left,
                true,
            );
            self.ui.rect(
                left,
                y + 29.0,
                step - 12.0,
                5.0,
                Color::new(0.0, 0.0, 0.0, 0.6),
            );
            self.ui.rect(
                left,
                y + 29.0,
                (step - 12.0) * value / 99.0,
                5.0,
                tone(value),
            );
        }
    }

    pub(super) fn team_rating(&self, members: &[usize]) -> Option<Rating> {
        Rating::team(members.iter().map(|&i| self.rating(i)))
    }
}
