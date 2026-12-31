use super::*;
use crate::i18n::tr3;
use std::cell::{Cell, RefCell};

const FILTERS: usize = 5;
pub(super) const STAGE_FILTER_FAVORITES: usize = 3;
pub(super) const STAGE_FILTER_RECENT: usize = 4;
const MAX_QUERY: usize = 24;
const CHIP_X: f32 = 430.0;
const CHIP_W: f32 = 86.0;
const CHIP_GAP: f32 = 4.0;
const HEADER_Y: f32 = 34.0;
const BOX: (f32, f32, f32, f32) = (886.0, 34.0, 354.0, 26.0);

type ViewKey = (usize, String, usize, u64);

thread_local! {
    static KIND: Cell<usize> = const { Cell::new(0) };
    static QUERY: RefCell<String> = const { RefCell::new(String::new()) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
    static VIEW: RefCell<Option<(ViewKey, Vec<usize>)>> = const { RefCell::new(None) };
}

fn query() -> String {
    QUERY.with(|q| q.borrow().to_lowercase())
}

pub(super) fn stage_filter() -> usize {
    KIND.with(|k| k.get())
}

pub(super) fn stage_kind_admits(kind: usize, mugen: bool, favorite: bool, recent: bool) -> bool {
    match kind {
        1 => !mugen,
        2 => mugen,
        STAGE_FILTER_FAVORITES => favorite,
        STAGE_FILTER_RECENT => recent,
        _ => true,
    }
}

pub(super) fn stage_admitted(
    stage: &crate::registry::StageEntry,
    kind: usize,
    favorite: bool,
    recent: bool,
    query: &str,
) -> bool {
    if !stage_kind_admits(kind, stage.mugen, favorite, recent) {
        return false;
    }
    query.is_empty()
        || crate::data::search_text::matches(
            &[&stage.name, crate::i18n::stage_names::shown(&stage.name)],
            query,
            |_| false,
        )
}

impl App {
    pub(crate) fn set_stage_filter(&mut self, kind: usize, text: &str) {
        KIND.with(|k| k.set(kind % FILTERS));
        QUERY.with(|q| *q.borrow_mut() = text.to_string());
        TYPING.with(|t| t.set(false));
    }

    pub(super) fn stage_view(&self) -> Vec<usize> {
        let kind = KIND.with(|k| k.get());
        let q = query();
        let key = (
            kind,
            q.clone(),
            self.reg.stages.len(),
            super::marks::stage_marks_revision(),
        );
        if let Some(v) = VIEW.with(|c| {
            c.borrow()
                .as_ref()
                .filter(|(k, _)| *k == key)
                .map(|(_, v)| v.clone())
        }) {
            return v;
        }
        let mut v = vec![0];
        for (i, s) in self.reg.stages.iter().enumerate() {
            let favorite = kind == STAGE_FILTER_FAVORITES && self.is_stage_favorite(i);
            let recent = kind == STAGE_FILTER_RECENT && self.recent_stage_rank(i).is_some();
            if !stage_admitted(s, kind, favorite, recent, &q) {
                continue;
            }
            v.push(i + 1);
        }
        if kind == STAGE_FILTER_RECENT {
            v[1..].sort_by_key(|&i| self.recent_stage_rank(i - 1).unwrap_or(usize::MAX));
        }
        VIEW.with(|c| *c.borrow_mut() = Some((key, v.clone())));
        v
    }

    pub(super) fn stage_typing(&mut self) -> bool {
        if !TYPING.with(|t| t.get()) {
            if is_key_pressed(KeyCode::Slash) {
                TYPING.with(|t| t.set(true));
                self.audio.sfx("select");
                return true;
            }
            if is_key_pressed(KeyCode::Tab) {
                KIND.with(|k| k.set((k.get() + 1) % FILTERS));
                self.audio.sfx("select");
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

    pub(super) fn stage_header(&mut self) {
        let labels = [
            crate::i18n::t("select.filter_all"),
            crate::i18n::t("select.filter_originals"),
            crate::i18n::t("select.filter_mugen"),
            tr3("FAVORITOS", "FAVORITES", "FAVORITOS"),
            tr3("RECENTES", "RECENT", "RECIENTES"),
        ];
        let kind = KIND.with(|k| k.get());
        for (n, label) in labels.iter().enumerate() {
            let x = CHIP_X + n as f32 * (CHIP_W + CHIP_GAP);
            if self.select_chip_w(x, HEADER_Y, CHIP_W, label, kind == n) && kind != n {
                KIND.with(|k| k.set(n));
                self.audio.sfx("select");
            }
        }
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
        let (shown, ink) = if q.is_empty() && !typing {
            (
                format!(
                    "{}{}",
                    self.key_tag("/"),
                    tr3("Buscar cenário…", "Search stage…", "Buscar escenario…")
                ),
                Color::new(1.0, 1.0, 1.0, 0.55),
            )
        } else {
            (format!("{q}{blink}"), WHITE)
        };
        self.ui
            .text(&shown, x + 10.0, y + 18.0, 14.0, ink, Align::Left, false);
        if self.clicked_rect(x, y, w, h) {
            TYPING.with(|t| t.set(!typing));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_kinds_select_originals_mugen_favorites_and_recent() {
        let stage = |mugen, favorite, recent| (mugen, favorite, recent);
        let all = [stage(false, true, true), stage(true, false, false)];
        for kind in 0..FILTERS {
            assert_eq!(
                all.iter()
                    .filter(|&&(m, f, r)| stage_kind_admits(kind, m, f, r))
                    .count(),
                match kind {
                    1 | 2 | STAGE_FILTER_FAVORITES | STAGE_FILTER_RECENT => 1,
                    _ => 2,
                }
            );
        }
        assert!(stage_kind_admits(STAGE_FILTER_FAVORITES, true, true, false));
        assert!(!stage_kind_admits(
            STAGE_FILTER_FAVORITES,
            true,
            false,
            true
        ));
        assert!(stage_kind_admits(STAGE_FILTER_RECENT, false, false, true));
        assert!(!stage_kind_admits(STAGE_FILTER_RECENT, false, true, false));
    }

    #[test]
    fn stage_select_pool_lists_every_native_stage_including_frontiers_and_example() {
        let registry = crate::data::registry::Registry::new();
        let shown: Vec<&str> = registry
            .stages
            .iter()
            .filter(|stage| stage_admitted(stage, 0, false, false, ""))
            .map(|stage| stage.id.as_str())
            .collect();
        for id in crate::stages::frontiers::FRONTIER_IDS {
            assert!(
                shown.contains(&format!("native:{id}").as_str()),
                "stage select missing {id}"
            );
        }
        for core in [
            "dojo",
            "neon",
            "bamboo",
            "plains",
            "spirit",
            "volcano",
            "brazil",
            "great_wall",
            "lighthouse_alexandria",
            "example",
        ] {
            assert!(
                shown.contains(&format!("native:{core}").as_str()),
                "stage select missing {core}"
            );
        }
        assert_eq!(shown.len(), registry.stages.len());
        assert!(registry
            .stages
            .iter()
            .all(|stage| stage_admitted(stage, 1, false, false, "")));
        assert!(registry
            .stages
            .iter()
            .any(|stage| stage_admitted(stage, 1, false, false, "glacial")));
        assert!(registry
            .stages
            .iter()
            .any(|stage| stage_admitted(stage, 1, false, false, "foundry")));
        assert!(registry
            .stages
            .iter()
            .any(|stage| stage_admitted(stage, 1, false, false, "atlantis")));
        assert!(registry
            .stages
            .iter()
            .any(|stage| stage_admitted(stage, 1, false, false, "orbital")));
        assert!(registry
            .stages
            .iter()
            .any(|stage| stage_admitted(stage, 1, false, false, "hollow")));
    }
}
