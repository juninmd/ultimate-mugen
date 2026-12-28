use super::*;

impl App {
    pub(crate) fn results_record_draw(&self) {
        let Some((best, is_new)) = LAST.with(Cell::get) else {
            return;
        };
        let hits = tr3("ACERTOS", "HITS", "GOLPES");
        let clock = clock_text(best.ticks);
        if is_new {
            let (x, y, w, h) = RIBBON;
            self.ui.rect(x, y, w, h, alpha(hex(GOLD), 0.96));
            self.ui.rect(x, y, w, 2.0, hex("#fff3b0"));
            let label = tr3(
                "★ NOVO RECORDE PESSOAL",
                "★ NEW PERSONAL BEST",
                "★ NUEVO RÉCORD PERSONAL",
            );
            let line = format!(
                "{label}  {} · {} {hits} · {clock}",
                rank_letter(best.rank),
                best.combo
            );
            self.ui.text_bold(
                &line,
                x + w * 0.5,
                y + 7.0,
                15.0,
                hex("#12051f"),
                hex("#ffe98a"),
                Align::Center,
            );
            self.ui
                .rect(RANK_TILE.0, RANK_TILE.1, RANK_TILE.2, 4.0, hex(GOLD));
        } else {
            let (x, y, w, h) = PILL;
            self.ui.rect(x, y, w, h, Color::new(0.08, 0.06, 0.18, 0.92));
            self.ui.rect_lines(x, y, w, h, 1.0, alpha(hex(GOLD), 0.75));
            let word = tr3("MELHOR", "BEST", "MEJOR");
            let line = format!(
                "{word} {} · {} {hits} · {clock}",
                rank_letter(best.rank),
                best.combo
            );
            self.ui.text(
                &line,
                x + w * 0.5,
                y + 7.0,
                13.0,
                hex(GOLD),
                Align::Center,
                true,
            );
        }
    }
}
