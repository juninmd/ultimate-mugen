use super::rating::Rating;
use super::*;
use crate::char_tuning::Tuning;
use crate::registry::{CharEntry, Src};
use std::cell::RefCell;
use std::collections::HashMap;

pub(crate) const SORT_MODES: usize = 5;

type Seen = (usize, Tuning);

fn seen(entry: &CharEntry) -> Seen {
    let data = match &entry.src {
        Src::Native(character) => Arc::as_ptr(character) as usize,
        Src::Mugen { vfs, .. } => Arc::as_ptr(vfs) as usize,
    };
    (data, crate::char_tuning::get(&entry.key))
}

thread_local! {
    static CACHE: RefCell<HashMap<String, (Seen, Rating)>> = RefCell::new(HashMap::new());
}

impl App {
    pub(crate) fn rating(&self, i: usize) -> Rating {
        let entry = &self.reg.chars[i];
        let now = seen(entry);
        if let Some((_, known)) = CACHE
            .with(|cache| cache.borrow().get(entry.key.as_str()).copied())
            .filter(|(then, _)| *then == now)
        {
            return known;
        }
        let rating = Rating::of(entry.stats());
        CACHE.with(|cache| cache.borrow_mut().insert(entry.key.clone(), (now, rating)));
        rating
    }

    pub(crate) fn sort_view(&self, view: &mut [usize]) {
        let mode = self.settings.sort % SORT_MODES;
        if mode == 0 {
            return;
        }
        if mode == 4 {
            view.sort_by_cached_key(|&a| self.reg.chars[a].name.to_uppercase());
            return;
        }
        let key = |s: Rating| match mode {
            1 => s.overall(),
            2 => s.life,
            _ => s.speed,
        };
        view.sort_by_cached_key(|&i| std::cmp::Reverse((key(self.rating(i)) * 100.0) as i32));
    }

    pub(crate) fn sort_label(&self) -> &'static str {
        [
            crate::i18n::t("select.sort_roster"),
            crate::i18n::t("select.sort_force"),
            crate::i18n::t("select.sort_life"),
            crate::i18n::t("select.sort_speed"),
            crate::i18n::t("select.sort_name"),
        ][self.settings.sort % SORT_MODES]
    }

    pub(crate) fn handle_select_keys(&mut self) -> bool {
        if is_key_pressed(KeyCode::M) && self.cycle_select_mode() {
            return true;
        }
        if is_key_pressed(KeyCode::G) {
            self.cycle_grid();
        }
        if is_key_pressed(KeyCode::O) {
            self.settings.sort = (self.settings.sort + 1) % SORT_MODES;
            self.settings.save();
            self.audio.sfx("select");
        }
        false
    }

    pub(crate) fn draw_tile_force(&self, cx: f32, cy: f32, cw: f32, ch: f32, i: usize) {
        let f = ((self.rating(i).overall() - 40.0) / 59.0).clamp(0.0, 1.0);
        self.ui
            .rect(cx, cy + ch - 3.0, cw, 3.0, Color::new(0.0, 0.0, 0.0, 0.5));
        self.ui.rect(cx, cy + ch - 3.0, cw * f, 3.0, hex("#ffcc33"));
    }
}
