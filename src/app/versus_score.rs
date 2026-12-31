use super::rating::{lead, Rating};
use super::rating_badge::long_names;
use super::*;
use crate::i18n::tr3;
use crate::poly;

const W: f32 = 472.0;
const H: f32 = 258.0;
const Y: f32 = 322.0;
const LEFT: f32 = (VW - W) / 2.0;
const RIGHT: f32 = LEFT + W;
const PAD: f32 = 18.0;
const ROW_Y: f32 = 100.0;
const ROW_STEP: f32 = 38.0;
const BAR: (f32, f32) = (104.0, 12.0);
const GOLD: &str = "#ffcc33";

fn settle(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

pub(super) fn verdict(gap: i32, sides: [&str; 2]) -> String {
    match gap {
        0 => tr3("EQUILÍBRIO TOTAL", "DEAD EVEN", "EQUILIBRIO TOTAL").to_string(),
        1.. => format!("{} +{gap}", sides[0]),
        _ => format!("{} +{}", sides[1], -gap),
    }
}

impl App {
    fn versus_ratings(&self) -> ([Rating; 2], [String; 2], &'static str) {
        let ids = [self.sel.0, self.sel.1];
        let teams = self.team.as_ref().and_then(|team| {
            Some([
                self.team_rating(&team.members[0])?,
                self.team_rating(&team.members[1])?,
            ])
        });
        if let Some(ratings) = teams {
            let name = |tag: &str| format!("{} {tag}", tr3("TIME", "TEAM", "EQUIPO"));
            return (
                ratings,
                self.versus_tags().map(name),
                tr3("MÉDIA DO TIME", "TEAM AVERAGE", "MEDIA DEL EQUIPO"),
            );
        }
        let name = |i: usize| {
            crate::registry::short_name(&self.reg.chars[i].name.to_uppercase()).to_string()
        };
        (
            ids.map(|i| self.rating(i)),
            ids.map(name),
            tr3("GERAL", "OVERALL", "GENERAL"),
        )
    }

    pub(super) fn draw_versus_score(&self, t: f32, cols: [Color; 2]) {
        let k = settle((t - 0.7) / 0.35);
        if k <= 0.0 {
            return;
        }
        let y = Y + (1.0 - k) * 30.0;
        let (ratings, names, title) = self.versus_ratings();
        let shape = |inset: f32| -> Vec<Vec2> {
            poly::chamfer(
                LEFT + inset,
                y + inset,
                W - 2.0 * inset,
                H - 2.0 * inset,
                18.0,
            )
            .iter()
            .map(|p| self.sp(p.x, p.y))
            .collect()
        };
        poly::grad_v(
            &shape(0.0),
            Color::new(0.1, 0.07, 0.2, 0.94 * k),
            Color::new(0.04, 0.02, 0.1, 0.94 * k),
        );
        poly::outline(
            &shape(1.0),
            1.4 * self.ui.s,
            Color::new(1.0, 1.0, 1.0, 0.18 * k),
        );
        self.ui
            .rect(LEFT + 18.0, y + H - 3.0, W - 36.0, 3.0, alpha(hex(GOLD), k));
        let count = settle((t - 0.8) / 0.7);
        let overall = ratings.map(Rating::overall);
        for (side, x) in [LEFT + PAD, RIGHT - PAD - 92.0].into_iter().enumerate() {
            self.ui
                .rect(x - 3.0, y + 13.0, 98.0, 70.0, alpha(cols[side], 0.9 * k));
            self.rating_box((x, y + 16.0, 92.0, 64.0), overall[side] * count, k);
        }
        let gap = lead(overall[0], overall[1]);
        self.ui.text(
            title,
            VW / 2.0,
            y + 40.0,
            22.0,
            alpha(hex(GOLD), k),
            Align::Center,
            true,
        );
        let line = verdict(gap, [&names[0], &names[1]]);
        let size = self.fit_size(&line, 22.0, 13.0, 220.0);
        self.ui.text(
            &self.fit_label(&line, size, 220.0),
            VW / 2.0,
            y + 70.0,
            size,
            alpha(WHITE, k * settle((t - 1.2) / 0.3)),
            Align::Center,
            true,
        );
        for (row, name) in long_names().iter().enumerate() {
            let grown = settle((t - 0.9 - 0.1 * row as f32) / 0.6);
            self.score_row(
                y + ROW_Y + row as f32 * ROW_STEP,
                name,
                [ratings[0].rows()[row], ratings[1].rows()[row]],
                grown,
                k,
            );
        }
    }

    fn score_row(&self, y: f32, name: &str, values: [f32; 2], grown: f32, k: f32) {
        let gap = lead(values[0], values[1]);
        for (side, value) in values.into_iter().enumerate() {
            let out = if side == 0 { -1.0 } else { 1.0 };
            let wins = if side == 0 { gap >= 0 } else { gap <= 0 };
            let edge = if side == 0 {
                LEFT + PAD
            } else {
                RIGHT - PAD - 46.0
            };
            self.rating_box(
                (edge, y, 46.0, 28.0),
                value * grown,
                k * if wins { 1.0 } else { 0.7 },
            );
            let near = VW / 2.0 + out * 62.0;
            let bar = |length: f32, color: Color| {
                let (top, bottom) = (y + 8.0, y + 8.0 + BAR.1);
                self.ui.quad(
                    [
                        vec2(near + out * 5.0, top),
                        vec2(near + out * (length + 5.0), top),
                        vec2(near + out * length, bottom),
                        vec2(near, bottom),
                    ],
                    color,
                );
            };
            bar(BAR.0, Color::new(1.0, 1.0, 1.0, 0.1 * k));
            let fill = ((value - 30.0) / 69.0).clamp(0.05, 1.0) * grown;
            bar(
                BAR.0 * fill,
                alpha(
                    super::rating_badge::tone(value * grown),
                    k * if wins { 1.0 } else { 0.5 },
                ),
            );
            if gap != 0 && wins {
                let tip = VW / 2.0 + out * 58.0;
                let points = [
                    vec2(tip, y + 14.0),
                    vec2(tip - out * 7.0, y + 9.0),
                    vec2(tip - out * 7.0, y + 19.0),
                ]
                .map(|p| self.sp(p.x, p.y));
                poly::solid(&points, alpha(hex(GOLD), k * grown));
            }
        }
        let size = self.fit_size(name, 15.0, 10.0, 84.0);
        self.ui.text(
            name,
            VW / 2.0,
            y + 19.0,
            size,
            alpha(WHITE, k),
            Align::Center,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verdict_names_the_side_that_leads() {
        assert_eq!(verdict(4, ["A", "B"]), "A +4");
        assert_eq!(verdict(-2, ["A", "B"]), "B +2");
        assert!(!verdict(0, ["A", "B"]).contains('+'));
    }
}
