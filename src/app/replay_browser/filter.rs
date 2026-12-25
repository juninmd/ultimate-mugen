use super::*;
use std::cell::{Cell, RefCell};

const MAX_QUERY: usize = 32;
const BOX: (f32, f32, f32, f32) = (860.0, 34.0, 380.0, 26.0);

thread_local! {
    static QUERY: RefCell<String> = const { RefCell::new(String::new()) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn normalize(text: &str) -> String {
    text.trim().to_lowercase()
}

pub(super) fn query() -> String {
    QUERY.with(|q| normalize(&q.borrow()))
}

fn raw_query() -> String {
    QUERY.with(|q| q.borrow().clone())
}

pub(super) fn edit_query(current: &mut String, typed: &str, backspace: bool) -> bool {
    let before = current.clone();
    for c in typed.chars().filter(|c| !c.is_control() && *c != '/') {
        if current.chars().count() < MAX_QUERY {
            current.push(c);
        }
    }
    if backspace {
        current.pop();
    }
    *current != before
}

pub(super) fn matches(label: &str, mode_label: &str, mode_key: &str, query: &str) -> bool {
    let q = normalize(query);
    if q.is_empty() {
        return true;
    }
    [label, mode_label, mode_key]
        .iter()
        .any(|field| field.to_lowercase().contains(&q))
}

pub(super) fn visible_indices(entries: &[crate::replays::Entry], query: &str) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            matches(
                &e.replay.label,
                crate::app::Mode::from_key(&e.replay.mode).label(),
                &e.replay.mode,
                query,
            )
        })
        .map(|(i, _)| i)
        .collect()
}

impl App {
    pub(super) fn replay_filter_keys(&mut self, cur: &mut usize) -> bool {
        if !TYPING.with(|t| t.get()) {
            if is_key_pressed(KeyCode::Slash) {
                TYPING.with(|t| t.set(true));
                self.replay_confirm = false;
                self.audio.sfx("select");
                return true;
            }
            if is_key_pressed(KeyCode::Escape) && !QUERY.with(|q| q.borrow().is_empty()) {
                QUERY.with(|q| q.borrow_mut().clear());
                *cur = 0;
                self.replay_confirm = false;
                self.audio.sfx("select");
                return true;
            }
            return false;
        }
        if is_key_pressed(KeyCode::Escape) {
            QUERY.with(|q| q.borrow_mut().clear());
            TYPING.with(|t| t.set(false));
            *cur = 0;
            self.replay_confirm = false;
            self.audio.sfx("select");
            return true;
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            TYPING.with(|t| t.set(false));
            self.audio.sfx("confirm");
            return true;
        }
        let typed = typed_text();
        let backspace = is_key_pressed(KeyCode::Backspace);
        let changed = QUERY.with(|q| edit_query(&mut q.borrow_mut(), &typed, backspace));
        if changed {
            *cur = 0;
            self.replay_confirm = false;
        }
        true
    }

    pub(super) fn replay_filter_header(&mut self, shown: usize, total: usize) {
        if total == 0 {
            return;
        }
        let (x, y, w, h) = BOX;
        let typing = TYPING.with(|t| t.get());
        let q = raw_query();
        let hover = self.hover_rect(x, y, w, h);
        self.ui.rect(
            x,
            y,
            w,
            h,
            Color::new(
                1.0,
                1.0,
                1.0,
                if typing {
                    0.16
                } else if hover {
                    0.11
                } else {
                    0.07
                },
            ),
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
        let (label, ink) = if q.is_empty() && !typing {
            (
                format!("{}{}", self.key_tag("/"), crate::i18n::t("replays.search")),
                Color::new(1.0, 1.0, 1.0, 0.55),
            )
        } else {
            (format!("{q}{blink}"), WHITE)
        };
        self.ui
            .text(&label, x + 10.0, y + 18.0, 14.0, ink, Align::Left, false);
        self.ui.text(
            &format!("{shown}/{total}"),
            x - 12.0,
            y + 18.0,
            14.0,
            hex("#a49cc0"),
            Align::Right,
            false,
        );
        if self.clicked_rect(x, y, w, h) {
            TYPING.with(|t| t.set(!typing));
            self.replay_confirm = false;
            self.audio.sfx(if TYPING.with(|t| t.get()) {
                "select"
            } else {
                "back"
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replays::{Entry, StoredReplay};
    use std::path::PathBuf;

    fn entry(label: &str, mode: &str) -> Entry {
        Entry {
            path: PathBuf::from(label),
            replay: StoredReplay {
                label: label.to_string(),
                saved_at: 0,
                mode: mode.to_string(),
                chars: ["a".into(), "b".into()],
                stage: "s".into(),
                palettes: [0, 0],
                member_palettes: vec![],
                seed: 1,
                life: [0.0, 0.0],
                teams: None,
                simul: false,
                tag: false,
                rules: StoredRules::default(),
                netplay: None,
                runs: vec![],
            },
        }
    }

    #[test]
    fn query_is_trimmed_and_case_insensitive() {
        assert_eq!(normalize("  KaiTo  "), "kaito");
        assert_eq!(normalize("   "), "");
    }

    #[test]
    fn matches_label_and_mode_ignoring_case_and_surrounding_spaces() {
        assert!(matches("Kaito vs Akio", "VERSUS CPU", "Cpu", ""));
        assert!(matches("Kaito vs Akio", "VERSUS CPU", "Cpu", "KAITO"));
        assert!(matches("Kaito vs Akio", "VERSUS CPU", "Cpu", " akio "));
        assert!(matches("Kaito vs Akio", "TREINO", "Training", "treino"));
        assert!(matches("Kaito vs Akio", "TREINO", "Training", "training"));
        assert!(!matches("Kaito vs Akio", "VERSUS CPU", "Cpu", "vegeta"));
    }

    #[test]
    fn edit_query_filters_slashes_and_controls_and_respects_the_limit() {
        let mut q = String::new();
        assert!(edit_query(&mut q, "Kai/to\n", false));
        assert_eq!(q, "Kaito");
        assert!(edit_query(&mut q, "", true));
        assert_eq!(q, "Kait");
        let mut full = "x".repeat(MAX_QUERY);
        assert!(!edit_query(&mut full, "y", false));
        assert_eq!(full.chars().count(), MAX_QUERY);
        assert!(edit_query(&mut full, "é", true));
        assert_eq!(full.chars().count(), MAX_QUERY - 1);
    }

    #[test]
    fn visible_indices_keep_order_and_match_fighter_or_mode() {
        let entries = [
            entry("Kaito vs Akio", "Cpu"),
            entry("Lian vs Jin", "Training"),
            entry("Kaito vs Lian", "Versus"),
        ];
        assert_eq!(visible_indices(&entries, ""), vec![0, 1, 2]);
        assert_eq!(visible_indices(&entries, "kaito"), vec![0, 2]);
        assert_eq!(visible_indices(&entries, "training"), vec![1]);
        assert!(visible_indices(&entries, "nobody").is_empty());
    }
}
