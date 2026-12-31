use super::*;
use crate::i18n::tr3;

const CARD: (f32, f32, f32, f32) = (720.0, 516.0, 520.0, 92.0);
const BUTTON: (f32, f32, f32, f32) = (1030.0, 540.0, 190.0, 44.0);

fn only_sample_fighters<'a>(mut ids: impl Iterator<Item = &'a str>) -> bool {
    ids.all(|id| id.starts_with("mugen:bundled:"))
}

impl App {
    pub(super) fn offer_more_fighters(&mut self) -> bool {
        if self.settings.mugen_only
            || self.market.loading_installed()
            || !only_sample_fighters(self.reg.chars.iter().map(|c| c.id.as_str()))
        {
            return false;
        }
        let (x, y, w, h) = CARD;
        crate::menu_art::glass(&self.ui, x, y, w, h, 1.0);
        self.ui.text(
            tr3(
                "Quer mais lutadores?",
                "Want more fighters?",
                "¿Quieres más luchadores?",
            ),
            x + 20.0,
            y + 36.0,
            21.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        self.ui.text(
            tr3(
                "Baixe de um repositório do GitHub,",
                "Download them from a GitHub repository,",
                "Descárgalos de un repositorio de GitHub,",
            ),
            x + 20.0,
            y + 60.0,
            15.0,
            hex("#c9c3dd"),
            Align::Left,
            false,
        );
        self.ui.text(
            tr3(
                "público ou privado.",
                "public or private.",
                "público o privado.",
            ),
            x + 20.0,
            y + 79.0,
            15.0,
            hex("#c9c3dd"),
            Align::Left,
            false,
        );
        let (bx, by, bw, bh) = BUTTON;
        self.ui.adapted_button(
            bx,
            by,
            bw,
            bh,
            tr3("ABRIR MERCADO", "OPEN MARKET", "ABRIR MERCADO"),
            true,
        );
        if !self.clicked_rect(bx, by, bw, bh) {
            return false;
        }
        self.audio.sfx("confirm");
        self.go(Screen::Market);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::only_sample_fighters;

    #[test]
    fn the_offer_goes_away_with_the_first_fighter_the_player_adds() {
        assert!(only_sample_fighters(
            ["mugen:bundled:chars/kfm/kfm.def"].into_iter()
        ));
        assert!(!only_sample_fighters(
            ["mugen:bundled:chars/kfm/kfm.def", "umf:own"].into_iter()
        ));
    }
}
