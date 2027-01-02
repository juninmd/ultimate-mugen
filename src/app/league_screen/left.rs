use super::LEFT;
use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::league::{self, Report};
use crate::ui::*;

impl App {
    pub(super) fn league_left_panel(
        &self,
        st: &league::LeagueState,
        report: Option<Report>,
        accent: Color,
        reveal: f32,
        pulse: f32,
    ) {
        let (lx, ly, lw, lh) = LEFT;
        let tier = st.tier();
        crate::menu_art::glass(&self.ui, lx, ly, lw, lh, reveal);
        self.ui.rect(lx, ly, lw * reveal, 4.0, accent);
        self.ui.text(
            tr3(
                "TEMPORADA 1 · ESCALADA CONTRA A CPU",
                "SEASON 1 · CLIMB AGAINST THE CPU",
                "TEMPORADA 1 · ESCALADA CONTRA LA CPU",
            ),
            lx + 24.0,
            ly + 32.0,
            13.0,
            hex("#a49cc0"),
            Align::Left,
            false,
        );
        self.ui.text_bold(
            tier.label(),
            lx + lw / 2.0,
            ly + 88.0,
            44.0,
            accent,
            BLACK,
            Align::Center,
        );
        self.ui.text_bold(
            &format!("{} LP", st.lp),
            lx + lw / 2.0,
            ly + 124.0,
            28.0,
            WHITE,
            BLACK,
            Align::Center,
        );
        let (bx, bw) = (lx + 24.0, lw - 48.0);
        self.ui
            .rect(bx, ly + 146.0, bw, 6.0, Color::new(1.0, 1.0, 1.0, 0.14));
        self.ui
            .rect(bx, ly + 146.0, bw * st.progress(), 6.0, accent);
        let next_txt = match tier.next() {
            Some(n) => format!("{} · {} LP", n.label(), n.threshold()),
            None => tr3("TOPO DA LIGA", "LEAGUE PEAK", "CIMA DE LA LIGA").to_string(),
        };
        self.ui.text(
            &format!("{} LP", tier.threshold()),
            bx,
            ly + 168.0,
            13.0,
            hex("#a49cc0"),
            Align::Left,
            false,
        );
        self.ui.text(
            &next_txt,
            bx + bw,
            ly + 168.0,
            13.0,
            accent,
            Align::Right,
            st.series.is_some(),
        );
        self.ui.text(
            &format!(
                "{} {}   ·   {} {}",
                tr3("VITÓRIAS", "WINS", "VICTORIAS"),
                st.wins,
                tr3("DERROTAS", "LOSSES", "DERROTAS"),
                st.losses
            ),
            bx,
            ly + 210.0,
            17.0,
            WHITE,
            Align::Left,
            true,
        );
        self.ui.text(
            &format!(
                "{} {}   ·   {} {}",
                tr3("SEQUÊNCIA", "STREAK", "RACHA"),
                st.streak,
                tr3("MELHOR", "BEST", "MEJOR"),
                st.best_streak
            ),
            bx,
            ly + 236.0,
            15.0,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        self.ui.rect(
            bx,
            ly + 262.0,
            bw,
            108.0,
            Color::new(0.08, 0.06, 0.14, 0.86),
        );
        self.ui.rect(bx, ly + 262.0, 5.0, 108.0, accent);
        self.league_series_box(st, tier, accent, bx, bw, ly);
        self.league_left_footer(report, accent, bx, bw, ly, pulse);
    }
}
