use super::*;
use std::cell::{Cell, RefCell};

const FAVORITES_FILE: &str = "stage_favorites.txt";
const RECENT_FILE: &str = "stage_recent.txt";
const RECENT_MAX: usize = 16;
const FAV_BTN: (f32, f32, f32, f32) = (VW - 232.0, 204.0, 188.0, 28.0);

thread_local! {
    static FAVORITES: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static RECENT: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static REVISION: Cell<u64> = const { Cell::new(0) };
}

pub(super) fn stage_marks_revision() -> u64 {
    REVISION.with(|r| r.get())
}

fn load(name: &str) -> Vec<String> {
    crate::storage::read(name)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

fn with_list<R>(
    cell: &'static std::thread::LocalKey<RefCell<Option<Vec<String>>>>,
    file: &str,
    f: impl FnOnce(&mut Vec<String>) -> R,
) -> R {
    cell.with(|c| f(c.borrow_mut().get_or_insert_with(|| load(file))))
}

fn save(name: &str, list: &[String]) {
    crate::storage::write(name, &list.join("\n"));
    REVISION.with(|r| r.set(r.get() + 1));
}

fn toggle_key(list: &mut Vec<String>, key: &str) -> bool {
    if let Some(at) = list.iter().position(|k| k == key) {
        list.remove(at);
        false
    } else {
        list.push(key.to_string());
        true
    }
}

fn record_recent(list: &mut Vec<String>, key: &str, max: usize) {
    list.retain(|k| k != key);
    list.insert(0, key.to_string());
    list.truncate(max);
}

impl App {
    pub(crate) fn is_stage_favorite(&self, i: usize) -> bool {
        let Some(stage) = self.reg.stages.get(i) else {
            return false;
        };
        with_list(&FAVORITES, FAVORITES_FILE, |list| {
            list.iter().any(|k| k == &stage.id)
        })
    }

    pub(crate) fn toggle_stage_favorite(&mut self, i: usize) -> bool {
        let Some(key) = self.reg.stages.get(i).map(|s| s.id.clone()) else {
            return false;
        };
        let now = with_list(&FAVORITES, FAVORITES_FILE, |list| {
            let now = toggle_key(list, &key);
            save(FAVORITES_FILE, list);
            now
        });
        self.audio.sfx(if now { "confirm" } else { "select" });
        now
    }

    pub(crate) fn note_recent_stage(&self, i: usize) {
        let Some(key) = self.reg.stages.get(i).map(|s| s.id.clone()) else {
            return;
        };
        with_list(&RECENT, RECENT_FILE, |list| {
            record_recent(list, &key, RECENT_MAX);
            save(RECENT_FILE, list);
        });
    }

    pub(crate) fn recent_stage_rank(&self, i: usize) -> Option<usize> {
        let stage = self.reg.stages.get(i)?;
        with_list(&RECENT, RECENT_FILE, |list| {
            list.iter().position(|k| k == &stage.id)
        })
    }

    pub(super) fn stage_favorite_button(&self, target: usize) {
        if target == 0 || target > self.reg.stages.len() {
            return;
        }
        let (x, y, w, h) = FAV_BTN;
        let on = self.is_stage_favorite(target - 1);
        let hover = self.hover_rect(x, y, w, h);
        let fill = if on {
            Color::new(1.0, 0.8, 0.2, 0.25)
        } else if hover {
            Color::new(1.0, 1.0, 1.0, 0.16)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.07)
        };
        self.ui.rect(x, y, w, h, fill);
        self.ui.rect_lines(
            x,
            y,
            w,
            h,
            1.0,
            Color::new(1.0, 1.0, 1.0, if on { 0.35 } else { 0.14 }),
        );
        let color = if on {
            hex("#ffcc33")
        } else {
            Color::new(1.0, 1.0, 1.0, 0.55)
        };
        crate::app::select_marks::star(&self.ui, x + 16.0, y + h * 0.5, 7.5, color);
        let text = if on {
            crate::i18n::tr3("Favorito · [F]", "Favorite · [F]", "Favorito · [F]")
        } else {
            crate::i18n::tr3("Favoritar · [F]", "Add favorite · [F]", "Favorito · [F]")
        };
        self.ui.text(
            text,
            x + 30.0,
            y + 19.0,
            13.5,
            if on {
                WHITE
            } else {
                Color::new(1.0, 1.0, 1.0, 0.65)
            },
            Align::Left,
            false,
        );
    }
}

pub(super) fn stage_fav_button_rect() -> (f32, f32, f32, f32) {
    FAV_BTN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_key_adds_then_removes_the_same_stage() {
        let mut list = Vec::new();
        assert!(toggle_key(&mut list, "dojo"));
        assert_eq!(list, ["dojo"]);
        assert!(!toggle_key(&mut list, "dojo"));
        assert!(list.is_empty());
    }

    #[test]
    fn record_recent_moves_to_front_and_caps_the_list() {
        let mut list = Vec::new();
        for i in 0..20 {
            record_recent(&mut list, &format!("stage-{i}"), RECENT_MAX);
        }
        assert_eq!(list.len(), RECENT_MAX);
        assert_eq!(list[0], "stage-19");
        record_recent(&mut list, "stage-10", RECENT_MAX);
        assert_eq!(list[0], "stage-10");
        assert_eq!(list.iter().filter(|k| *k == "stage-10").count(), 1);
        assert_eq!(list.len(), RECENT_MAX);
    }
}
