use super::{LIST_Y, RIGHT, ROW_H};
use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::league::{self, Tier};
use crate::ui::*;

impl App {
    pub(super) fn league_right_panel(
        &self,
        st: &league::LeagueState,
        tier: Tier,
        accent: Color,
        reveal: f32,
    ) {
        let (rx, ry, rw, rh) = RIGHT;
        crate::menu_art::glass(&self.ui, rx, ry, rw, rh, reveal);
        let pool = self.league_pool();
        let foe = self.league_opponent(st);
        let foe_name = self
            .reg
            .chars
            .get(foe)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let stage_name = self
            .reg
            .stages
            .get(self.league_stage(st))
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let head = if st.series.is_some() {
            tr3("DUELO DE PROMOÇÃO", "PROMOTION BOUT", "DUELO DE ASCENSO")
        } else {
            tr3("PRÓXIMO DESAFIO", "NEXT CHALLENGE", "PRÓXIMO DESAFÍO")
        };
        self.ui
            .text(head, rx + 24.0, ry + 34.0, 14.0, accent, Align::Left, true);
        self.ui.text_bold(
            &foe_name.to_uppercase(),
            rx + 24.0,
            ry + 78.0,
            36.0,
            WHITE,
            BLACK,
            Align::Left,
        );
        let idx = pool.iter().position(|&i| i == foe).map_or(1, |i| i + 1);
        self.ui.text(
            &format!(
                "{} {}/{}",
                tr3("ADVERSÁRIO", "OPPONENT", "RIVAL"),
                idx,
                pool.len().max(1)
            ),
            rx + rw - 24.0,
            ry + 44.0,
            14.0,
            hex("#a49cc0"),
            Align::Right,
            false,
        );
        let lvl = self.league_level().unwrap_or(tier.ai_level());
        self.ui.text(
            &format!(
                "{} {}/8  ·  {}: {}",
                tr3("IA", "AI", "IA"),
                lvl,
                tr3("CENÁRIO", "STAGE", "ESCENARIO"),
                stage_name
            ),
            rx + 24.0,
            ry + 108.0,
            15.0,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        let (gain, loss_note) = if st.series.is_some() {
            (
                tr3(
                    "VITÓRIA: 1 ponto na série",
                    "WIN: 1 series point",
                    "VICTORIA: 1 punto en la serie",
                )
                .to_string(),
                tr3(
                    "DERROTA: 1 ponto contra",
                    "LOSS: 1 point against",
                    "DERROTA: 1 punto en contra",
                )
                .to_string(),
            )
        } else {
            (
                format!(
                    "{} +{} LP",
                    tr3("VITÓRIA", "WIN", "VICTORIA"),
                    st.win_reward()
                ),
                format!(
                    "{} -{} LP",
                    tr3("DERROTA", "LOSS", "DERROTA"),
                    league::LOSS_LP
                ),
            )
        };
        self.ui.text(
            &format!("{gain}  ·  {loss_note}"),
            rx + 24.0,
            ry + 136.0,
            14.0,
            hex("#8fe3a8"),
            Align::Left,
            false,
        );
        self.ui.rect(
            rx + 24.0,
            ry + 160.0,
            rw - 48.0,
            1.5,
            Color::new(1.0, 1.0, 1.0, 0.12),
        );
        self.ui.text(
            tr3("ESCALADA DA LIGA", "LEAGUE LADDER", "ESCALADA DE LA LIGA"),
            rx + 24.0,
            ry + 186.0,
            14.0,
            hex("#a49cc0"),
            Align::Left,
            true,
        );
        for (i, row_tier) in Tier::ALL.iter().enumerate() {
            let y = LIST_Y + i as f32 * ROW_H;
            let [rr, rg, rb] = row_tier.color();
            let tc = Color::new(rr, rg, rb, 1.0);
            let (current, passed) = (*row_tier == tier, row_tier.index() < tier.index());
            let bg = if current {
                Color::new(rr, rg, rb, 0.20)
            } else {
                Color::new(1.0, 1.0, 1.0, 0.04)
            };
            self.ui.rect(rx + 24.0, y, rw - 48.0, ROW_H - 8.0, bg);
            self.ui.rect(rx + 24.0, y, 5.0, ROW_H - 8.0, tc);
            self.ui.text(
                row_tier.label(),
                rx + 44.0,
                y + 30.0,
                19.0,
                if current { tc } else { WHITE },
                Align::Left,
                current,
            );
            self.ui.text(
                &format!("{} LP", row_tier.threshold()),
                rx + 180.0,
                y + 28.0,
                14.0,
                hex("#a49cc0"),
                Align::Left,
                false,
            );
            let tag = if current {
                tr3("VOCÊ", "YOU", "TÚ")
            } else if passed {
                tr3("SUPERADA", "CLEARED", "SUPERADA")
            } else {
                ""
            };
            self.ui.text(
                tag,
                rx + rw - 44.0,
                y + 29.0,
                14.0,
                if current { accent } else { hex("#7f88ad") },
                Align::Right,
                current,
            );
        }
        self.ui.text(
            tr3(
                "[ESQ/DIR] muda o adversário da rodada",
                "[LEFT/RIGHT] changes the round's opponent",
                "[IZQ/DER] cambia el rival de la ronda",
            ),
            rx + 24.0,
            ry + 520.0,
            13.0,
            hex("#7f88ad"),
            Align::Left,
            false,
        );
    }
}
