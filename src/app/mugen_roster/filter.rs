use super::super::*;
use crate::data::search_text;
use crate::i18n::tr3;
use std::cell::{Cell, RefCell};

const MAX_QUERY: usize = 24;
const BOX: (f32, f32, f32, f32) = (660.0, 140.0, 330.0, 32.0);

thread_local! {
    static QUERY: RefCell<String> = const { RefCell::new(String::new()) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn query() -> String {
    QUERY.with(|q| q.borrow().clone())
}

pub(super) fn typing() -> bool {
    TYPING.with(|t| t.get())
}

pub(super) fn busy() -> bool {
    BUSY.with(|b| b.get())
}

pub(super) fn active() -> bool {
    QUERY.with(|q| !q.borrow().is_empty())
}

pub(crate) fn reset() {
    QUERY.with(|q| q.borrow_mut().clear());
    TYPING.with(|t| t.set(false));
    BUSY.with(|b| b.set(false));
    let mut ui = super::state();
    ui.cur = 0;
    super::set(ui);
}

pub(super) fn keeps(all: bool, mugen: bool, fields: &[&str], query: &str) -> bool {
    (all || mugen) && (query.is_empty() || search_text::matches(fields, query, |_| false))
}

pub(super) fn empty_text() -> &'static str {
    if active() {
        tr3(
            "Nenhum personagem corresponde à busca.",
            "No characters match the search.",
            "Ningún personaje coincide con la búsqueda.",
        )
    } else {
        tr3(
            "Nenhum personagem importado ainda.",
            "No characters imported yet.",
            "Ningún personaje importado todavía.",
        )
    }
}

impl App {
    pub(crate) fn set_roster_filter(&mut self, text: &str, typing: bool) {
        QUERY.with(|q| *q.borrow_mut() = text.to_string());
        TYPING.with(|t| t.set(typing));
        BUSY.with(|b| b.set(false));
    }

    pub(crate) fn roster_filter_keys(&mut self) -> bool {
        if !typing() {
            if is_key_pressed(KeyCode::Slash) {
                TYPING.with(|t| t.set(true));
                BUSY.with(|b| b.set(true));
                self.audio.sfx("select");
                return true;
            }
            let cleared = is_key_pressed(KeyCode::Escape) && active();
            if cleared {
                reset();
                self.audio.sfx("select");
            }
            BUSY.with(|b| b.set(cleared));
            return cleared;
        }
        let before = query();
        QUERY.with(|q| {
            let mut q = q.borrow_mut();
            for c in typed_text()
                .chars()
                .filter(|c| !c.is_control() && *c != '/')
            {
                if q.chars().count() < MAX_QUERY {
                    q.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                q.pop();
            }
        });
        if query() != before {
            let mut ui = super::state();
            ui.cur = 0;
            super::set(ui);
        }
        if is_key_pressed(KeyCode::Escape) {
            reset();
        } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            TYPING.with(|t| t.set(false));
            self.audio.sfx("confirm");
        }
        BUSY.with(|b| b.set(true));
        true
    }

    pub(crate) fn roster_filter_box(&mut self) {
        let (x, y, w, h) = BOX;
        let typing = typing();
        let q = query();
        let hover = self.hover_rect(x, y, w, h);
        let fill = if typing || !q.is_empty() {
            Color::new(0.25, 0.66, 1.0, 0.22)
        } else if hover {
            Color::new(1.0, 1.0, 1.0, 0.14)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.07)
        };
        self.ui.rect(x, y, w, h, fill);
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
        if q.is_empty() && !typing {
            let label = format!(
                "{} {}",
                self.key_tag("/"),
                tr3(
                    "Buscar personagem…",
                    "Search character…",
                    "Buscar personaje…"
                )
            );
            self.ui.text(
                &label,
                x + 10.0,
                y + 21.0,
                14.0,
                Color::new(1.0, 1.0, 1.0, 0.65),
                Align::Left,
                false,
            );
        } else {
            let blink = if typing && (self.ui.t * 2.0) as i32 % 2 == 0 {
                "_"
            } else {
                ""
            };
            let shown = format!("{q}{blink}");
            self.ui
                .text(&shown, x + 10.0, y + 21.0, 15.0, WHITE, Align::Left, false);
        }
        if self.clicked_rect(x, y, w, h) {
            TYPING.with(|t| t.set(!typing));
            BUSY.with(|b| b.set(false));
            self.audio.sfx("select");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_filters_by_name_id_author_and_series_for_mugen_or_all() {
        let fields = ["Véspera", "vespera", "Autor X", "Série Y"];
        assert!(keeps(true, true, &fields, "vespera"));
        assert!(keeps(true, true, &fields, "autor serie"));
        assert!(!keeps(true, true, &fields, "zzz"));
        assert!(!keeps(false, false, &fields, "vespera"));
        assert!(keeps(false, true, &fields, "vespera"));
    }

    #[test]
    fn clearing_resets_query_typing_and_busy() {
        QUERY.with(|q| *q.borrow_mut() = "kfm".into());
        TYPING.with(|t| t.set(true));
        BUSY.with(|b| b.set(true));
        reset();
        assert_eq!(query(), "");
        assert!(!typing());
        assert!(!busy());
        assert!(!active());
    }
}
