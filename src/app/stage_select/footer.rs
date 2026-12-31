use super::*;

impl App {
    pub(super) fn trim_far_previews(&self, view: &[usize]) {
        if TRIMMED_ROW.with(|t| t.replace(self.stage_row)) == self.stage_row {
            return;
        }
        let lo = (self.stage_row * PAGE).saturating_sub(PREVIEW_KEEP);
        let hi = (self.stage_row * PAGE + PAGE + PREVIEW_KEEP).min(view.len());
        let mut keep: Vec<usize> = view[lo..hi]
            .iter()
            .filter_map(|v| v.checked_sub(1))
            .collect();
        keep.sort_unstable();
        self.reg
            .trim_stage_previews(|i| keep.binary_search(&i).is_ok());
    }

    pub(super) fn stage_footer(&self, view: &[usize], pos: usize) {
        let n = view.len();
        let tr = crate::i18n::tr3;
        let counter = format!(
            "{} {}",
            tr("Cenário", "Stage", "Escenario"),
            super::carousel::counter_label(view, pos)
        );
        let text = if self.c.touch.enabled {
            counter
        } else {
            format!(
                "{counter} · [Tab] {} · [/] {} · [F] {} · [M] {}: {} · PgUp/PgDn · Home/End",
                tr("filtro", "filter", "filtro"),
                tr("buscar", "search", "buscar"),
                tr("favorito", "favorite", "favorito"),
                tr("música", "music", "música"),
                super::super::music_pick::label(),
            )
        };
        self.ui.text(
            &text,
            156.0,
            700.0,
            15.0,
            hex("#a79fc4"),
            Align::Left,
            false,
        );
        let (bx, by, bw, bh) = (VW - 330.0, 680.0, 300.0, 28.0);
        self.ui
            .rect(bx, by, bw, bh, Color::new(0.06, 0.04, 0.12, 0.88));
        let tag = format!(
            "{}: {}",
            tr("Música", "Music", "Música"),
            super::super::music_pick::label()
        );
        self.ui.text(
            &tag,
            bx + 12.0,
            by + 19.0,
            15.0,
            hex("#ffcc33"),
            Align::Left,
            false,
        );
        if self.clicked_rect(bx, by, bw, bh) {
            super::super::music_pick::cycle(1);
        }
        if n == 1 {
            let msg = match super::filter::stage_filter() {
                super::filter::STAGE_FILTER_FAVORITES => tr(
                    "Nenhum cenário favorito ainda",
                    "No favorite stages yet",
                    "Ningún escenario favorito aún",
                ),
                super::filter::STAGE_FILTER_RECENT => tr(
                    "Nenhum cenário recente ainda",
                    "No recent stages yet",
                    "Ningún escenario reciente aún",
                ),
                _ => tr(
                    "Nenhum cenário encontrado",
                    "No stages found",
                    "Ningún escenario encontrado",
                ),
            };
            self.ui.text(
                msg,
                VW * 0.5 + carousel::CARD_W * 0.6 + 20.0,
                540.0,
                20.0,
                hex("#ff4d6d"),
                Align::Left,
                true,
            );
        }
    }
}
