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
        let meter = rivalry::vendetta::affinity_meter(record);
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
        self.ui.text(
            &format!(
                "{}  {}  ·  {}{}",
                tr3("Afinidade", "Affinity", "Afinidad"),
                meter,
                tr3("Dívida", "Debt", "Deuda"),
                debt
            ),
            64.0,
            266.0,
            18.0,
            alpha(WHITE, 0.82),
            Align::Left,
            false,
        );
        if pending.vow > 0 {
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
