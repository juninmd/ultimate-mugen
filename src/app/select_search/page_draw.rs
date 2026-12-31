use super::super::rating_badge::short_names;
use super::*;
use crate::i18n::tr3;

impl App {
    pub(super) fn draw_search_page(&mut self, hits: &[usize], rows: usize) {
        crate::screen_art::ScreenArt::Select.background(&self.ui);
        self.ui.text(
            tr3("BUSCAR LUTADOR", "SEARCH FIGHTER", "BUSCAR LUCHADOR"),
            40.0,
            56.0,
            30.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        self.ui
            .rect(40.0, 84.0, 1200.0, 50.0, Color::new(1.0, 1.0, 1.0, 0.1));
        self.ui
            .rect_lines(40.0, 84.0, 1200.0, 50.0, 2.0, hex("#3fa9ff"));
        let blink = if (self.ui.t * 2.0) as i32 % 2 == 0 {
            "_"
        } else {
            " "
        };
        let shown = format!("{}{}", QUERY.with(|q| q.borrow().clone()), blink);
        self.ui
            .text(&shown, 56.0, 119.0, 26.0, WHITE, Align::Left, true);
        let count = format!("{} / {}", hits.len(), self.search_scope_len());
        self.ui.text(
            &count,
            1240.0,
            70.0,
            16.0,
            hex("#a49cc0"),
            Align::Right,
            false,
        );
        let pick = PICK.with(|p| p.get()).min(hits.len().saturating_sub(1));
        let top = pick.saturating_sub(rows - 1);
        for (row, &i) in hits.iter().skip(top).take(rows).enumerate() {
            let y = ROW_Y + row as f32 * ROW_STEP;
            let on = top + row == pick;
            self.ui.rect(
                40.0,
                y,
                1200.0,
                34.0,
                Color::new(1.0, 1.0, 1.0, if on { 0.18 } else { 0.05 }),
            );
            if on {
                self.ui
                    .rect_lines(40.0, y, 1200.0, 34.0, 2.0, hex("#ffcc33"));
            }
            self.search_row(i, y);
        }
        if hits.is_empty() {
            self.ui.text(
                tr3(
                    "Nenhum lutador encontrado",
                    "No fighters found",
                    "Ningún luchador encontrado",
                ),
                40.0,
                190.0,
                20.0,
                hex("#ff4d6d"),
                Align::Left,
                true,
            );
        }
        let tip = tr3(
            "Digite nome, autor ou série · Setas escolhem · Enter aplica · Esc limpa",
            "Type a name, author or series · Arrows pick · Enter applies · Esc clears",
            "Escribe nombre, autor o serie · Flechas eligen · Enter aplica · Esc limpia",
        );
        if !self.osk_shown() {
            self.ui
                .text(tip, 156.0, 700.0, 15.0, hex("#a79fc4"), Align::Left, false);
        }
    }

    pub(crate) fn draw_empty_search(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.ui.text(
            tr3(
                "Nenhum lutador encontrado",
                "No fighters found",
                "Ningún luchador encontrado",
            ),
            x + w / 2.0,
            y + h * 0.42,
            24.0,
            hex("#ff4d6d"),
            Align::Center,
            true,
        );
        self.ui.text(
            tr3(
                "Ajuste a busca ou o filtro — [Esc] limpa a busca",
                "Change the search or filter — [Esc] clears the search",
                "Cambia la búsqueda o el filtro — [Esc] limpia la búsqueda",
            ),
            x + w / 2.0,
            y + h * 0.42 + 30.0,
            15.0,
            hex("#a79fc4"),
            Align::Center,
            false,
        );
        let (bw, bh) = (230.0, 42.0);
        let (bx, by) = (x + (w - bw) / 2.0, y + h * 0.42 + 54.0);
        self.ui.adapted_button(
            bx,
            by,
            bw,
            bh,
            tr3("LIMPAR BUSCA", "CLEAR SEARCH", "LIMPIAR BÚSQUEDA"),
            true,
        );
        if self.clicked_rect(bx, by, bw, bh) {
            clear_query();
            self.sel_row = 0;
            self.audio.sfx("select");
        }
    }

    fn search_row(&mut self, i: usize, y: f32) {
        self.face_tile(i, 46.0, y, 34.0, 1.0);
        let muted = hex("#a49cc0");
        let e = &self.reg.chars[i];
        self.ui.rect(40.0, y, 6.0, 34.0, rgb(e.color));
        self.ui
            .text(&e.name, 94.0, y + 24.0, 20.0, WHITE, Align::Left, true);
        let origin = if e.mugen {
            "M.U.G.E.N"
        } else {
            tr3("Original", "Original", "Original")
        };
        let credit = credit(
            origin,
            crate::i18n::fighter_lines::shown(&e.series),
            &e.author,
        );
        let credit = crate::credit_line::truncate(&credit, 60);
        self.ui
            .text(&credit, 520.0, y + 23.0, 14.0, muted, Align::Left, false);
        let s = self.rating(i);
        self.rating_box((1184.0, y + 4.0, 40.0, 26.0), s.overall(), 1.0);
        for (column, (label, value)) in short_names().iter().zip(s.rows()).enumerate() {
            let right = 1166.0 - (3 - column) as f32 * 66.0;
            self.ui.text(
                &format!("{value:.0}"),
                right,
                y + 23.0,
                14.0,
                WHITE,
                Align::Right,
                false,
            );
            self.ui.text(
                label,
                right - 22.0,
                y + 23.0,
                12.0,
                muted,
                Align::Right,
                false,
            );
        }
    }
}

fn credit(origin: &str, series: &str, author: &str) -> String {
    let mut parts = vec![origin];
    for part in [series, author] {
        if !part.is_empty() && !parts.contains(&part) {
            parts.push(part);
        }
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::credit;

    #[test]
    fn the_credit_line_says_each_thing_once() {
        assert_eq!(
            credit("M.U.G.E.N", "M.U.G.E.N", "Elecbyte"),
            "M.U.G.E.N · Elecbyte"
        );
        assert_eq!(credit("Original", "Series", ""), "Original · Series");
    }
}
