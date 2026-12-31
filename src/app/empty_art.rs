use super::market_text::mt;
use super::*;

impl App {
    pub(super) fn market_empty_state(
        &self,
        browse: bool,
        has_repo: bool,
        listing_now: bool,
        rx: f32,
        ry: f32,
        rw: f32,
    ) {
        let msg = if !browse {
            mt("Nenhum item instalado ainda. Use Explorar para baixar.")
        } else if !has_repo {
            mt("Adicione um repositório para começar.")
        } else if listing_now {
            mt("Lendo o repositório no GitHub…")
        } else {
            mt("Nada encontrado aqui (ou ainda não listado). Pressione R para atualizar.")
        };
        let cx = rx + rw / 2.0;
        let pulse = 0.45 + 0.4 * (ume_shell::quad::get_time() as f32 * 2.2).sin().abs();
        let icon = Color::new(0.13, 0.9, 1.0, pulse);
        let size = self.fit_size(msg, 20.0, 13.0, rw - 80.0);
        let card_w = (self.ui.measure(msg, size, false) + 72.0).min(rw - 20.0);
        self.ui.adapted_glass(
            cx - card_w / 2.0,
            ry + 148.0,
            card_w,
            118.0,
            hex("#22e8ff"),
            1.0,
        );
        self.ui.rect(cx - 18.0, ry + 194.0, 36.0, 4.0, icon);
        self.ui.rect(cx - 2.0, ry + 178.0, 4.0, 36.0, icon);
        self.ui.text(
            msg,
            rx + rw / 2.0,
            ry + 244.0,
            size,
            hex("#e6e0f5"),
            Align::Center,
            false,
        );
    }

    pub(super) fn replay_selection_bar(&self, cur: usize) {
        let y = crate::spring::follow("replays.sel", 100.0 + cur as f32 * 46.0);
        self.ui
            .adapted_highlight(("replays.selx", "replays.sely"), 50.0, y, 1180.0, 40.0);
    }

    pub(super) fn replays_empty_state(&self) {
        let cx = VW / 2.0;
        let pulse = 0.5 + 0.4 * (ume_shell::quad::get_time() as f32 * 2.0).sin().abs();
        self.ui.quad(
            [
                vec2(cx - 14.0, 224.0),
                vec2(cx - 14.0, 264.0),
                vec2(cx + 20.0, 244.0),
                vec2(cx + 20.0, 244.0),
            ],
            Color::new(1.0, 0.8, 0.2, pulse),
        );
        self.ui.text(
            crate::i18n::t("replays.empty"),
            VW / 2.0,
            300.0,
            26.0,
            hex("#a49cc0"),
            Align::Center,
            false,
        );
        self.ui.text(
            crate::i18n::t("replays.empty_hint"),
            VW / 2.0,
            340.0,
            20.0,
            hex("#a49cc0"),
            Align::Center,
            false,
        );
    }
}
