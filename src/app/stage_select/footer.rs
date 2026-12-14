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

    pub(super) fn stage_footer(&self, pos: usize, n: usize) {
        let tr = crate::i18n::tr3;
        let text = format!(
            "{} {}/{} · [Tab] {} · [/] {} · [M] {}: {} · PgUp/PgDn · Home/End",
            tr("Cenário", "Stage", "Escenario"),
            pos + 1,
            n,
            tr("filtro", "filter", "filtro"),
            tr("buscar", "search", "buscar"),
            tr("música", "music", "música"),
            super::super::music_pick::label(),
        );
        self.ui
            .text(&text, 156.0, 700.0, 15.0, hex("#a79fc4"), Align::Left, false);
        if n == 1 {
            let msg = tr(
                "Nenhum cenário encontrado",
                "No stages found",
                "Ningún escenario encontrado",
            );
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
