use super::*;

pub(crate) const CATEGORY_COUNT: u8 = 7;
pub(crate) const FILTER_3D: u8 = 6;

#[derive(Clone, Copy)]
pub(crate) struct CharKind {
    pub mugen: bool,
    pub boss: bool,
    pub three_d: bool,
    pub favorite: bool,
    pub recent: bool,
}

pub(crate) fn category_admits(filter: u8, k: CharKind) -> bool {
    match filter {
        1 => !k.mugen && !k.boss && !k.three_d,
        2 => k.mugen,
        3 => k.boss,
        super::select_marks::FILTER_FAVORITES => k.favorite,
        super::select_marks::FILTER_RECENT => k.recent,
        FILTER_3D => k.three_d,
        _ => true,
    }
}

impl App {
    pub(crate) fn set_select_filter(&mut self, filter: u8) {
        self.sel_filter = filter % CATEGORY_COUNT;
    }

    pub(crate) fn offers_filter(&self, filter: u8) -> bool {
        !self.reg.only_mugen_fighters()
            || matches!(
                filter,
                0 | super::select_marks::FILTER_FAVORITES | super::select_marks::FILTER_RECENT
            )
    }

    pub(crate) fn next_filter(&mut self) {
        let everyone = self.playable().len();
        for filter in self.sel_filter + 1..CATEGORY_COUNT {
            self.sel_filter = filter;
            if self.offers_filter(filter) && self.char_view().len() < everyone {
                return;
            }
        }
        self.sel_filter = 0;
    }

    pub(crate) fn category_scope(&self, i: usize) -> bool {
        let e = &self.reg.chars[i];
        let kind = CharKind {
            mugen: e.mugen,
            boss: e.boss,
            three_d: crate::model3d::is_3d(&e.id),
            favorite: self.is_favorite(i),
            recent: self.recent_rank(i).is_some(),
        };
        category_admits(self.sel_filter, kind) && self.author_matches(i)
    }

    pub(crate) fn category_matches(&self, i: usize) -> bool {
        self.category_scope(i) && self.search_matches(i)
    }

    pub(crate) fn category_label(&self) -> &'static str {
        Self::category_labels()[self.sel_filter as usize % CATEGORY_COUNT as usize]
    }

    pub(crate) fn category_labels() -> [&'static str; CATEGORY_COUNT as usize] {
        [
            crate::i18n::t("select.filter_all"),
            crate::i18n::t("select.filter_originals"),
            crate::i18n::t("select.filter_mugen"),
            crate::i18n::t("select.filter_bosses"),
            crate::i18n::tr3("FAVORITOS", "FAVORITES", "FAVORITOS"),
            crate::i18n::tr3("RECENTES", "RECENT", "RECIENTES"),
            crate::i18n::tr3("3D", "3D", "3D"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn kind(mugen: bool, boss: bool, three_d: bool) -> CharKind {
        CharKind {
            mugen,
            boss,
            three_d,
            favorite: false,
            recent: false,
        }
    }

    fn registry() -> [CharKind; 6] {
        [
            kind(false, false, false),
            kind(true, false, false),
            kind(false, true, false),
            kind(false, true, false),
            kind(false, false, true),
            kind(true, false, true),
        ]
    }

    #[test]
    fn all_filter_lists_every_registry_char_including_bosses_npcs_and_3d() {
        let roster = registry();
        let shown = (0..roster.len())
            .filter(|&i| category_admits(0, roster[i]))
            .count();
        assert_eq!(shown, roster.len());
    }

    #[test]
    fn bosses_filter_keeps_bosses_and_npcs_visible() {
        let roster = registry();
        let shown: Vec<usize> = (0..roster.len())
            .filter(|&i| category_admits(3, roster[i]))
            .collect();
        assert_eq!(shown, vec![2, 3]);
    }

    #[test]
    fn originals_filter_still_excludes_bosses() {
        let roster = registry();
        assert!(!category_admits(1, roster[2]));
        assert!(category_admits(1, roster[0]));
    }
}
