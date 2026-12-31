use super::super::rating::lead;
use super::super::rating_badge::long_names;
use super::super::versus_score::verdict;
use super::*;

const X: f32 = 516.0;
const W: f32 = VW - 2.0 * X;
const Y: f32 = 300.0;
const STEP: f32 = 46.0;

impl App {
    pub(super) fn compare_verdict(&self, ids: [usize; 2], age: f32) {
        let k = ((age - 0.3) / 0.3).clamp(0.0, 1.0);
        let ratings = ids.map(|i| self.rating(i));
        let names = ids.map(|i| {
            crate::registry::short_name(&self.reg.chars[i].name.to_uppercase()).to_string()
        });
        self.ui.text(
            tr3(
                "QUEM LEVA VANTAGEM",
                "WHO HAS THE EDGE",
                "QUIÉN LLEVA VENTAJA",
            ),
            VW / 2.0,
            Y - 60.0,
            18.0,
            alpha(hex("#ffcc33"), k),
            Align::Center,
            true,
        );
        let line = verdict(
            lead(ratings[0].overall(), ratings[1].overall()),
            [&names[0], &names[1]],
        );
        let size = self.fit_size(&line, 30.0, 16.0, W);
        self.ui.text(
            &self.fit_label(&line, size, W),
            VW / 2.0,
            Y - 24.0,
            size,
            alpha(WHITE, k),
            Align::Center,
            true,
        );
        for (row, name) in long_names().iter().enumerate() {
            let y = Y + row as f32 * STEP;
            let gap = lead(ratings[0].rows()[row], ratings[1].rows()[row]);
            self.glass(X, y, W, STEP - 8.0, side_accent(usize::from(gap < 0)), k);
            self.ui.text(
                name,
                VW / 2.0,
                y + 25.0,
                17.0,
                alpha(WHITE, k),
                Align::Center,
                true,
            );
            if gap == 0 {
                self.ui.text(
                    "=",
                    X + 24.0,
                    y + 26.0,
                    20.0,
                    alpha(WHITE, 0.6 * k),
                    Align::Center,
                    true,
                );
                self.ui.text(
                    "=",
                    X + W - 24.0,
                    y + 26.0,
                    20.0,
                    alpha(WHITE, 0.6 * k),
                    Align::Center,
                    true,
                );
                continue;
            }
            let (x, align) = if gap > 0 {
                (X + 14.0, Align::Left)
            } else {
                (X + W - 14.0, Align::Right)
            };
            self.ui.text(
                &format!("+{}", gap.abs()),
                x,
                y + 27.0,
                22.0,
                alpha(side_accent(usize::from(gap < 0)), k),
                align,
                true,
            );
        }
    }
}
