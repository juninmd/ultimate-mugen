use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::league::{self, Tier};
use crate::ui::*;

impl App {
    pub(super) fn league_series_box(
        &self,
        st: &league::LeagueState,
        tier: Tier,
        accent: Color,
        bx: f32,
        bw: f32,
        ly: f32,
    ) {
        if let Some(series) = st.series {
            let target = st.series_target().unwrap_or(Tier::Master);
            self.ui.text(
                tr3("SÉRIE DE PROMOÇÃO", "PROMOTION SERIES", "SERIE DE ASCENSO"),
                bx + 18.0,
                ly + 284.0,
                14.0,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
            self.ui.text_bold(
                target.label(),
                bx + 18.0,
                ly + 314.0,
                24.0,
                accent,
                BLACK,
                Align::Left,
            );
            for i in 0..league::SERIES_NEED {
                let w = if i < series.wins {
                    hex("#8fe3a8")
                } else {
                    Color::new(1.0, 1.0, 1.0, 0.16)
                };
                let l = if i < series.losses {
                    hex("#ff5c77")
                } else {
                    Color::new(1.0, 1.0, 1.0, 0.16)
                };
                self.ui
                    .rect(bx + bw - 150.0 + i as f32 * 22.0, ly + 300.0, 16.0, 16.0, w);
                self.ui
                    .rect(bx + bw - 150.0 + i as f32 * 22.0, ly + 324.0, 16.0, 16.0, l);
            }
            self.ui.text(
                tr3(
                    "2 vitórias sobem · 2 derrotas encerram",
                    "2 wins promote · 2 losses end it",
                    "2 victorias ascienden · 2 derrotas lo cierran",
                ),
                bx + 18.0,
                ly + 350.0,
                13.0,
                hex("#a49cc0"),
                Align::Left,
                false,
            );
        } else {
            let head = match tier.next() {
                Some(n) => format!(
                    "{} {}",
                    tr3("PRÓXIMA DIVISÃO", "NEXT TIER", "PRÓXIMA DIVISIÓN"),
                    n.label()
                ),
                None => tr3(
                    "VOCÊ É O MESTRE DA LIGA",
                    "YOU ARE THE LEAGUE MASTER",
                    "ERES EL MAESTRO DE LA LIGA",
                )
                .to_string(),
            };
            self.ui.text(
                &head,
                bx + 18.0,
                ly + 286.0,
                15.0,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
            self.ui.text(
                &format!(
                    "{} +{} LP · {} +{} LP",
                    tr3("VITÓRIA", "WIN", "VICTORIA"),
                    st.win_reward(),
                    tr3("PERFEITO", "PERFECT", "PERFECTO"),
                    league::PERFECT_BONUS
                ),
                bx + 18.0,
                ly + 314.0,
                15.0,
                WHITE,
                Align::Left,
                false,
            );
            let note = if tier.next().is_none() {
                tr3(
                    "Você atingiu o topo da liga",
                    "You reached the top of the league",
                    "Llegaste a la cima de la liga",
                )
            } else if st.at_floor() && tier != Tier::Bronze {
                tr3(
                    "PROTEÇÃO DE REBAIXAMENTO ATIVA",
                    "DEMOTION SHIELD ACTIVE",
                    "PROTECCIÓN DE DESCENSO ACTIVA",
                )
            } else {
                tr3(
                    "Vença para acumular LP e abrir uma série de promoção",
                    "Win to earn LP and open a promotion series",
                    "Gana para acumular LP y abrir una serie de ascenso",
                )
            };
            self.ui.text(
                note,
                bx + 18.0,
                ly + 342.0,
                12.0,
                hex("#a49cc0"),
                Align::Left,
                false,
            );
        }
    }
}
