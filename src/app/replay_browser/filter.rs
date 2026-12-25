use super::*;
use std::cell::{Cell, RefCell};

const MAX_QUERY: usize = 32;
const BOX: (f32, f32, f32, f32) = (866.0, 30.0, 374.0, 30.0);

thread_local! {
    static QUERY: RefCell<String> = const { RefCell::new(String::new()) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
}

fn query() -> String {
    QUERY.with(|q| q.borrow().clone())
}

impl App {
    pub(crate) fn set_replay_filter(&mut self, text: &str) {
        QUERY.with(|q| *q.borrow_mut() = text.to_string());
        TYPING.with(|t| t.set(false));
    }

    pub(super) fn replay_visible(&self) -> Vec<usize> {
        let q = query();
        if q.is_empty() {
            return (0..self.replay_list.len()).collect();
        }
        let mut out = Vec::new();
        for (i, e) in self.replay_list.iter().enumerate() {
            let r = &e.replay;
            let mut fields: Vec<&str> = vec![
                r.label.as_str(),
                crate::app::Mode::from_key(&r.mode).label(),
                r.stage.as_str(),
            ];
            if let Some(st) = self
                .reg
                .stages
                .iter()
                .find(|st| st.id.eq_ignore_ascii_case(&r.stage))
            {
                fields.push(st.name.as_str());
                fields.push(crate::i18n::stage_names::shown(&st.name));
            }
            let mut ids: Vec<&str> = r.chars.iter().map(String::as_str).collect();
            if let Some(teams) = &r.teams {
                for side in teams {
                    ids.extend(side.iter().map(String::as_str));
                }
            }
            for id in ids {
                fields.push(id);
                if let Some(c) = self
                    .reg
                    .chars
                    .iter()
                    .find(|c| c.id.eq_ignore_ascii_case(id) || c.name.eq_ignore_ascii_case(id))
                {
                    fields.push(c.name.as_str());
                }
            }
            if crate::data::search_text::matches(&fields, &q, |_| false) {
                out.push(i);
            }
        }
        out
    }

    pub(super) fn replay_typing(&mut self) -> bool {
        if !TYPING.with(|t| t.get()) {
            if is_key_pressed(KeyCode::Slash) {
                TYPING.with(|t| t.set(true));
                self.audio.sfx("select");
                return true;
            }
            if is_key_pressed(KeyCode::Escape) && !query().is_empty() {
                QUERY.with(|q| q.borrow_mut().clear());
                self.audio.sfx("select");
                return true;
            }
            return false;
        }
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
        if is_key_pressed(KeyCode::Escape) {
            QUERY.with(|q| q.borrow_mut().clear());
            TYPING.with(|t| t.set(false));
        } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            TYPING.with(|t| t.set(false));
            self.audio.sfx("confirm");
        }
        true
    }

    pub(super) fn replay_search_box(&mut self, shown: usize, total: usize) {
        let (x, y, w, h) = BOX;
        let typing = TYPING.with(|t| t.get());
        let q = QUERY.with(|q| q.borrow().clone());
        self.ui.rect(
            x,
            y,
            w,
            h,
            Color::new(1.0, 1.0, 1.0, if typing { 0.16 } else { 0.07 }),
        );
        self.ui.rect_lines(
            x,
            y,
            w,
            h,
            if typing { 2.0 } else { 1.0 },
            if typing {
                hex("#3fa9ff")
            } else {
                Color::new(1.0, 1.0, 1.0, 0.2)
            },
        );
        let blink = if typing && (self.ui.t * 2.0) as i32 % 2 == 0 {
            "_"
        } else {
            ""
        };
        let (text, ink) = if q.is_empty() && !typing {
            (
                format!("{}{}", self.key_tag("/"), crate::i18n::t("replays.search")),
                Color::new(1.0, 1.0, 1.0, 0.55),
            )
        } else {
            (format!("{q}{blink}"), WHITE)
        };
        self.ui
            .text(&text, x + 10.0, y + 20.0, 14.0, ink, Align::Left, false);
        if !q.is_empty() || (shown != total && !typing) {
            self.ui.text(
                &format!("{shown}/{total}"),
                x + w - 10.0,
                y + 20.0,
                13.0,
                hex("#a49cc0"),
                Align::Right,
                false,
            );
        }
        if self.clicked_rect(x, y, w, h) {
            TYPING.with(|t| t.set(!typing));
            self.audio.sfx("select");
        }
    }

    pub(super) fn replay_filter_empty(&self) {
        self.ui.text(
            crate::i18n::t("replays.search_empty"),
            VW / 2.0,
            300.0,
            22.0,
            hex("#ff4d6d"),
            Align::Center,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::data::search_text::matches;

    #[test]
    fn empty_query_matches_every_replay() {
        assert!(matches(&["Akio vs Lian", "Cpu"], "", |_| false));
        assert!(matches(&["Akio vs Lian", "Cpu"], "   ", |_| false));
    }

    #[test]
    fn every_word_can_match_a_different_field() {
        let fields = ["Akio vs Lian", "Arcade", "akio", "lian", "plains"];
        assert!(matches(&fields, "akio plains", |_| false));
        assert!(matches(&fields, "arcade lian", |_| false));
        assert!(!matches(&fields, "akio dojo", |_| false));
    }

    #[test]
    fn search_ignores_case_and_accents() {
        let fields = ["João vs Lian", "Coração"];
        assert!(matches(&fields, "JOAO", |_| false));
        assert!(matches(&fields, "coracao", |_| false));
        assert!(matches(&fields, "joão coração", |_| false));
    }
}
