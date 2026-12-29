use super::*;
use crate::app::select_search::Osk;
use crate::data::search_text;

const MAX_QUERY: usize = 24;

pub(super) fn pack_matches(name: &str, id: &str, query: &str) -> bool {
    query.trim().is_empty() || search_text::matches(&[name, id], query, |_| false)
}

impl App {
    pub(crate) fn market_search_snapshot(&self) -> (&str, usize, usize) {
        (
            &self.market_ui.query,
            self.market_ui.filtered,
            self.market_ui.unfiltered,
        )
    }

    pub(super) fn market_search_clear(&mut self) {
        self.market_ui.query.clear();
        self.market_ui.typing = false;
        self.market_ui.cur = 0;
        self.market_ui.scroll = 0;
    }

    pub(super) fn market_search_cursor_reset(&mut self) {
        self.market_ui.cur = 0;
        self.market_ui.scroll = 0;
    }

    pub(super) fn market_search_keys(&mut self, entry_modal: bool) -> bool {
        if entry_modal {
            return false;
        }
        if !self.market_ui.typing {
            if is_key_pressed(KeyCode::Slash) {
                self.market_ui.typing = true;
                self.audio.sfx("select");
                return true;
            }
            if !self.market_ui.query.is_empty()
                && (is_key_pressed(KeyCode::Escape) || self.c.pressed(nav::BACK))
            {
                self.market_search_clear();
                self.audio.sfx("select");
                return true;
            }
            return false;
        }
        let osk = if self.osk_shown() {
            self.osk_press()
        } else {
            None
        };
        let before = self.market_ui.query.clone();
        let typed = match osk {
            Some(Osk::Char(c)) => c.to_string(),
            _ => typed_text(),
        };
        for c in typed.chars().filter(|c| !c.is_control() && *c != '/') {
            if self.market_ui.query.chars().count() < MAX_QUERY {
                self.market_ui.query.push(c);
            }
        }
        let back = is_key_pressed(KeyCode::Backspace) || osk == Some(Osk::Back);
        if back {
            self.market_ui.query.pop();
        }
        if self.market_ui.query != before {
            self.market_search_cursor_reset();
        }
        let close = is_key_pressed(KeyCode::Escape)
            || osk == Some(Osk::Close)
            || (self.c.pressed(nav::BACK) && !is_key_pressed(KeyCode::Backspace));
        if close {
            self.market_search_clear();
            self.audio.sfx("select");
        } else if is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter)
            || osk == Some(Osk::Ok)
        {
            self.market_ui.typing = false;
            self.audio.sfx("confirm");
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_matches_pack_name_and_id_ignoring_case_accents_and_words() {
        assert!(pack_matches("Goku_SS4", "pack:chars/Goku_SS4.zip", "goku"));
        assert!(pack_matches(
            "Goku_SSJ4_UMF",
            "pack:umf/Goku_SSJ4_UMF.zip",
            "goku umf"
        ));
        assert!(pack_matches("Véspera", "pack:chars/Vespera.zip", "VESPERA"));
        assert!(pack_matches(
            "StreetPack",
            "pack:chars/StreetPack.zip",
            "street pack"
        ));
        assert!(!pack_matches(
            "Goku_SS4",
            "pack:chars/Goku_SS4.zip",
            "batman"
        ));
        assert!(pack_matches("Goku_SS4", "pack:chars/Goku_SS4.zip", "   "));
        assert!(pack_matches(
            "anything",
            "pack:chars/StreetPack.zip",
            "street"
        ));
    }
}
