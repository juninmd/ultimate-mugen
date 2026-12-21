use super::mugen_roster::Roster;
use super::*;
use crate::i18n::tr3;
use std::sync::atomic::{AtomicU32, Ordering};
use ume_engine::chardef::CharDef;

const BOX: (f32, f32, f32, f32) = (930.0, 150.0, 310.0, 172.0);
const TRAIN: (f32, f32, f32, f32) = (700.0, 64.0, 280.0, 34.0);

static DRAWN: AtomicU32 = AtomicU32::new(0);

impl App {
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn sheet_preview_frames() -> u32 {
        DRAWN.load(Ordering::Relaxed)
    }

    pub(super) fn sheet_preview(&mut self, i: usize, def: Option<&CharDef>, ui: &mut Roster) {
        let (x, y, w, h) = BOX;
        crate::menu_art::glass(&self.ui, x, y, w, h, 1.0);
        self.ui.text(
            tr3("PRÉVIA", "PREVIEW", "VISTA PREVIA"),
            x + 10.0,
            y + 18.0,
            13.0,
            hex("#8a8fa6"),
            Align::Left,
            true,
        );
        let key = (ui.cur, ui.move_cur);
        if ui.preview_for != key {
            ui.preview_for = key;
            ui.preview_t = 0.0;
        }
        ui.preview_t += get_frame_time();
        if !self.sheet_art_ready(i) {
            let text = tr3("Carregando…", "Loading…", "Cargando…");
            self.ui.text(
                text,
                x + w / 2.0,
                y + h / 2.0 + 6.0,
                16.0,
                hex("#a49cc0"),
                Align::Center,
                false,
            );
            return;
        }
        let drawn = def
            .and_then(|d| d.movelist.get(ui.move_cur).map(|mv| (d, mv)))
            .filter(|(d, _)| !crate::model3d::is_3d(&d.id))
            .is_some_and(|(d, mv)| {
                self.draw_move_loop(
                    d,
                    mv,
                    (ui.preview_t * 60.0) as u32,
                    (x + 6.0, y + 26.0, w - 12.0, h - 32.0),
                )
            });
        if drawn {
            DRAWN.fetch_add(1, Ordering::Relaxed);
        } else {
            let text = tr3("Sem prévia", "No preview", "Sin vista previa");
            self.ui.text(
                text,
                x + w / 2.0,
                y + h / 2.0 + 6.0,
                16.0,
                hex("#a49cc0"),
                Align::Center,
                false,
            );
        }
    }

    fn sheet_art_ready(&self, i: usize) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_sprites::ready(&self.reg.chars[i]).unwrap_or(true)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = i;
            true
        }
    }

    pub(super) fn sheet_train_button(&mut self, i: usize, ui: &mut Roster) {
        let (x, y, w, h) = TRAIN;
        self.ui
            .adapted_plate(x, y, w, h, Some(alpha(hex("#ffcc33"), 0.55)));
        let label = tr3(
            "TREINAR COM ELE (ENTER)",
            "TRAIN WITH THEM (ENTER)",
            "ENTRENAR CON ÉL (ENTER)",
        );
        self.ui.text(
            label,
            x + w / 2.0,
            y + 23.0,
            16.0,
            WHITE,
            Align::Center,
            true,
        );
        if self.c.pressed(nav::OK) || self.clicked_rect(x, y, w, h) {
            ui.train = Some(i);
        }
    }

    pub(super) fn start_training_with(&mut self, i: usize) {
        self.sel_filter = 0;
        self.set_mode(Mode::Training);
        let foe = if self.sel.1 < self.reg.chars.len() {
            self.sel.1
        } else {
            i
        };
        self.go(Screen::Select {
            cur: [i, foe],
            picking: 0,
            picked: [None, None],
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::mugen_roster::{set, state, take_train};

    #[test]
    fn training_request_is_taken_once_and_closes_the_sheet() {
        let mut ui = state();
        ui.sheet = true;
        ui.direct = true;
        ui.all = true;
        ui.train = Some(7);
        set(ui);
        assert_eq!(take_train(), Some(7));
        let after = state();
        assert!(
            !after.sheet && !after.direct && !after.all,
            "the catalog must not reopen the sheet on return"
        );
        assert_eq!(take_train(), None, "a request fires only once");
    }
}
