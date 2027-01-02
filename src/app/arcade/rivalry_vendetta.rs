use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::rivalry;
use crate::ui::*;

use super::RivalAfter;

impl App {
    pub(in crate::app) fn draw_rival_vendetta(
        &mut self,
        pending: &RivalAfter,
        record: &rivalry::Record,
    ) {
        let consequence = rivalry::vendetta::consequence_line(
            record,
            pending.hero_won,
            &pending.hero_name,
            &pending.rival_name,
        );
        let filled = rivalry::vendetta::affinity_fill(record);
        let label = rivalry::vendetta::affinity_label(record);
        self.ui.text(
            &consequence,
            64.0,
            232.0,
            20.0,
            hex("#ffd27a"),
            Align::Left,
            false,
        );
        let debt = if pending.debt > 0 {
            format!(" {}", pending.debt)
        } else {
            tr3(" limpa", " clear", " limpia").to_string()
        };
        let label_w = self.ui.text(
            tr3("Afinidade", "Affinity", "Afinidad"),
            64.0,
            266.0,
            18.0,
            alpha(WHITE, 0.82),
            Align::Left,
            false,
        );
        let bar_x = 64.0 + label_w + 14.0;
        self.ui.rect(
            bar_x - 3.0,
            264.0,
            12.0 * 13.0 + 3.0,
            15.0,
            alpha(WHITE, 0.12),
        );
        for i in 0..12 {
            let cell = if i < filled {
                hex("#ffd27a")
            } else {
                Color::new(0.16, 0.13, 0.22, 0.95)
            };
            self.ui
                .rect(bar_x + i as f32 * 13.0, 266.0, 10.0, 11.0, cell);
        }
        self.ui.text(
            &format!("{}  ·  {}{}", label, tr3("Dívida", "Debt", "Deuda"), debt),
            bar_x + 12.0 * 13.0 + 10.0,
            266.0,
            18.0,
            alpha(WHITE, 0.82),
            Align::Left,
            false,
        );
        if pending.debt == 0 && pending.vow > 0 {
            self.ui.text(
                &rivalry::vendetta::vow_line(&pending.hero_name, &pending.rival_name),
                64.0,
                292.0,
                18.0,
                hex("#9fe3a1"),
                Align::Left,
                false,
            );
        }
    }
}
