use super::*;
use crate::ui_tokens::*;

impl App {
    pub(super) fn select_palette_strip(&mut self, side: usize, pal: i32, team_mode: bool) {
        let count = crate::settings::PALETTE_COUNT as i32;
        let (x, y, w, h) = (VW - 40.0 - 256.0, 320.0, 256.0, 36.0);
        crate::menu_art::glass(&self.ui, x, y, w, h, 0.55);
        let label = format!("{} {pal}/{count}", crate::i18n::t("select.palette"));
        self.ui.text(
            &label,
            x + 8.0,
            y + 15.0,
            13.0,
            Color::new(1.0, 1.0, 1.0, 0.88),
            Align::Left,
            true,
        );
        for n in 1..=count {
            let bx = x + 2.0 + (n - 1) as f32 * 20.0;
            let by = y + 21.0;
            let on = n == pal;
            if self.clicked_rect(bx, by, 18.0, 11.0) {
                if team_mode {
                    self.pal_pick = n;
                } else {
                    self.pal[side.min(1)] = n;
                }
                self.settings.pal1 = self.side_pal(0) as usize;
                self.settings.pal2 = self.side_pal(1) as usize;
                self.settings.save();
            }
            let fill = if on {
                hex("#ffcc33")
            } else {
                Color::new(1.0, 1.0, 1.0, 0.14)
            };
            self.ui.rect(bx, by, 18.0, 11.0, fill);
        }
    }
}
