use super::select_stats::SORT_MODES;
use super::*;

const X0: f32 = 430.0;
const W: f32 = 98.0;
const GAP: f32 = 4.0;
pub(super) const H: f32 = 26.0;
const FILTER_Y: f32 = 12.0;
const SORT_Y: f32 = 44.0;
const SLANT: f32 = 6.0;
const TEXT: f32 = 13.5;

impl App {
    pub(crate) fn select_chip(&self, x: f32, y: f32, label: &str, on: bool) -> bool {
        self.select_chip_w(x, y, W, label, on)
    }

    pub(crate) fn select_chip_w(&self, x: f32, y: f32, w: f32, label: &str, on: bool) -> bool {
        let hover = self.hover_rect(x, y, w, H);
        let fill = if on {
            Color::new(1.0, 0.8, 0.2, 0.9)
        } else if hover {
            Color::new(1.0, 1.0, 1.0, 0.2)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.08)
        };
        self.ui.quad(
            [
                vec2(x + SLANT, y),
                vec2(x + w, y),
                vec2(x + w - SLANT, y + H),
                vec2(x, y + H),
            ],
            fill,
        );
        let ink = if on {
            hex("#12051f")
        } else {
            Color::new(1.0, 1.0, 1.0, 0.88)
        };
        let size = self.fit_size(label, TEXT, 10.0, w - 2.0 * SLANT);
        self.ui.text(
            &self.fit_label(label, size, w - 2.0 * SLANT),
            x + w / 2.0,
            y + 18.0,
            size,
            ink,
            Align::Center,
            true,
        );
        self.clicked_rect(x, y, w, H)
    }

    pub(crate) fn select_chips(&mut self) -> bool {
        let Screen::Select {
            mut cur,
            picking,
            picked,
        } = self.screen
        else {
            return false;
        };
        if self.search_pill() || self.author_chip() {
            return true;
        }
        self.favorite_button(cur[picking.min(1)]);
        let filters = Self::category_labels();
        let sorts = [
            crate::i18n::t("select.sort_roster"),
            crate::i18n::t("select.sort_force"),
            crate::i18n::t("select.sort_life"),
            crate::i18n::t("select.sort_speed"),
            crate::i18n::t("select.sort_name"),
        ];
        let mut changed = false;
        let widths = super::select_chip_layout::filter_widths(
            &filters.map(|l| self.ui.measure(l, TEXT, true)),
            GAP,
        );
        let mut x = X0;
        for (n, label) in filters.iter().enumerate() {
            if !self.offers_filter(n as u8) {
                continue;
            }
            let (cx, cw) = (x, widths[n]);
            x += cw + GAP;
            if self.select_chip_w(cx, FILTER_Y, cw, label, self.sel_filter as usize == n)
                && self.sel_filter as usize != n
            {
                self.sel_filter = n as u8;
                changed = true;
            }
        }
        for (n, label) in sorts.iter().enumerate().take(SORT_MODES) {
            let x = X0 + n as f32 * (W + GAP);
            if self.select_chip(x, SORT_Y, label, self.settings.sort % SORT_MODES == n)
                && self.settings.sort % SORT_MODES != n
            {
                self.settings.sort = n;
                self.settings.save();
                changed = true;
            }
        }
        if !changed {
            return false;
        }
        let view = self.char_view();
        if self.sel_filter != 0 && view.len() == self.playable().len() {
            if (super::select_marks::FILTER_FAVORITES..=super::select_marks::FILTER_RECENT)
                .contains(&self.sel_filter)
            {
                self.msg = crate::i18n::tr3(
                    "Nenhum lutador aqui ainda: [F] favorita, escolher um lutador o põe em recentes",
                    "Nothing here yet: [F] adds a favorite, picking a fighter adds it to recent",
                    "Nada aquí todavía: [F] marca favorito, elegir un luchador lo pone en recientes",
                )
                .to_string();
            }
            self.sel_filter = 0;
        }
        let p = picking.min(1);
        if !view.contains(&cur[p]) {
            cur[p] = view[0];
        }
        self.sel_row = 0;
        self.audio.sfx("select");
        self.screen = Screen::Select {
            cur,
            picking,
            picked,
        };
        true
    }
}
