use super::*;
use crate::i18n::{fill, tr3};

const BOX: (f32, f32, f32, f32) = (866.0, 74.0, 374.0, 32.0);
const CLEAR_W: f32 = 24.0;

impl App {
    pub(super) fn market_search_box(&mut self, entry_modal: bool, total: usize) {
        let (x, y, w, h) = BOX;
        let typing = self.market_ui.typing;
        let q = self.market_ui.query.clone();
        let hover = !entry_modal && self.hover_rect(x, y, w, h);
        let fill_color = if typing || !q.is_empty() {
            Color::new(0.25, 0.66, 1.0, 0.22)
        } else if hover {
            Color::new(1.0, 1.0, 1.0, 0.14)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.07)
        };
        self.ui.rect(x, y, w, h, fill_color);
        self.ui.rect_lines(
            x,
            y,
            w,
            h,
            2.0,
            if typing {
                hex("#3fa9ff")
            } else {
                Color::new(1.0, 1.0, 1.0, 0.25)
            },
        );
        let clear_on = !entry_modal && !q.is_empty();
        let count_right = if clear_on {
            x + w - CLEAR_W - 16.0
        } else {
            x + w - 10.0
        };
        let (shown, ink) = if q.is_empty() && !typing {
            (
                format!("{}{}", self.key_tag("/"), mt("Buscar pacote…")),
                Color::new(1.0, 1.0, 1.0, 0.65),
            )
        } else {
            let blink = if typing && (self.ui.t * 2.0) as i32 % 2 == 0 {
                "_"
            } else {
                ""
            };
            (format!("{q}{blink}"), WHITE)
        };
        self.ui
            .text(&shown, x + 10.0, y + 21.0, 14.0, ink, Align::Left, false);
        let count = format!("{total} / {}", self.market_ui.unfiltered);
        self.ui.text(
            &count,
            count_right,
            y + 20.0,
            12.0,
            if total == 0 && !q.trim().is_empty() {
                hex("#ff9e6d")
            } else {
                hex("#a49cc0")
            },
            Align::Right,
            false,
        );
        let clear_clicked = if clear_on {
            let cx = x + w - CLEAR_W - 6.0;
            let cy = y + 4.0;
            let hover_x = self.hover_rect(cx, cy, CLEAR_W, h - 8.0);
            self.ui.rect(
                cx,
                cy,
                CLEAR_W,
                h - 8.0,
                alpha(hex("#ff4d6d"), if hover_x { 0.7 } else { 0.35 }),
            );
            self.ui.text(
                "×",
                cx + CLEAR_W / 2.0,
                y + 21.0,
                15.0,
                WHITE,
                Align::Center,
                true,
            );
            !entry_modal && self.clicked_rect(cx, cy, CLEAR_W, h - 8.0)
        } else {
            false
        };
        if clear_clicked {
            self.market_search_clear();
            self.audio.sfx("select");
        } else if !entry_modal && self.clicked_rect(x, y, w, h) {
            self.market_ui.typing = !typing;
            if !self.market_ui.typing {
                self.market_search_cursor_reset();
            }
            self.audio.sfx("select");
        }
    }

    pub(super) fn market_search_empty(
        &mut self,
        rx: f32,
        ry: f32,
        rw: f32,
        modal: bool,
        acts: &mut Vec<Act>,
    ) {
        let q = self.market_ui.query.trim().to_string();
        let line = fill(
            tr3(
                "Nenhum pacote corresponde a \"{q}\"",
                "No packs match \"{q}\"",
                "Ningún paquete coincide con \"{q}\"",
            ),
            &[("q", &q)],
        );
        self.ui.text(
            &line,
            rx + rw / 2.0,
            ry + 214.0,
            21.0,
            hex("#ff9e6d"),
            Align::Center,
            true,
        );
        if self.market_button(
            rx + rw / 2.0 - 120.0,
            ry + 242.0,
            240.0,
            mt("Limpar busca"),
            "Esc",
            hex("#3fa9ff"),
            !modal,
        ) && !modal
        {
            acts.push(Act::ClearSearch);
        }
        let hint = tr3(
            "Enter ou Esc limpam a busca e mostram todos os pacotes.",
            "Enter or Esc clears the search and shows every pack.",
            "Enter o Esc limpian la búsqueda y muestran todos los paquetes.",
        );
        self.ui.text(
            hint,
            rx + rw / 2.0,
            ry + 306.0,
            15.0,
            hex("#a49cc0"),
            Align::Center,
            false,
        );
    }
}
