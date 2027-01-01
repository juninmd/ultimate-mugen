use crate::app::App;
use crate::gfx::*;
use crate::ui::*;

impl App {
    pub(super) fn draw_true_ending_seal(&self, t: f32) {
        let Some(run) = self.story.as_ref() else {
            return;
        };
        if run.phase != crate::story::Phase::Victory
            || !crate::story::true_ending::qualifies(&run.pacts, &run.branch_choices)
        {
            return;
        }
        let a = ((t - 0.2) / 0.4).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let gold = hex("#ffd36a");
        let y = 74.0;
        self.ui
            .rect(430.0, y, 420.0, 34.0, Color::new(0.0, 0.0, 0.0, 0.55 * a));
        self.ui.text(
            &format!(
                "{}  ·  {}",
                crate::story::true_ending::title(),
                crate::story::true_ending::card_name()
            ),
            640.0,
            y + 23.0,
            16.0,
            Color::new(gold.r, gold.g, gold.b, a),
            Align::Center,
            true,
        );
    }
}
