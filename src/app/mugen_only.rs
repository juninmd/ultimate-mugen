use super::{App, Screen};
use crate::i18n::tr3;

impl App {
    pub(crate) fn mugen_only_value(&self) -> &'static str {
        if !self.reg.has_bundled_fighters() {
            tr3("Sempre", "Always", "Siempre")
        } else if self.settings.mugen_only {
            tr3("Ligado", "On", "Activado")
        } else {
            tr3("Desligado", "Off", "Desactivado")
        }
    }

    pub(crate) fn toggle_mugen_only(&mut self) -> bool {
        if !self.reg.has_bundled_fighters() {
            return false;
        }
        if matches!(
            self.screen,
            Screen::Settings {
                from_fight: true,
                ..
            }
        ) {
            self.msg = tr3(
                "Termine a luta antes de mudar o elenco.",
                "Finish the fight before changing the roster.",
                "Termina el combate antes de cambiar el plantel.",
            )
            .into();
            return false;
        }
        let want = !self.settings.mugen_only;
        if !self.reg.set_mugen_only(want) {
            return false;
        }
        self.settings.mugen_only = want;
        self.session = None;
        self.survival = None;
        self.story = None;
        self.tower = None;
        self.tournament = None;
        self.team = None;
        self.sel_filter = 0;
        self.after_registry_change();
        true
    }

    pub(super) fn menu_stand_in(&self, item: usize) -> Option<usize> {
        if !self.reg.only_mugen_fighters() {
            return None;
        }
        let pool: Vec<usize> = (0..self.reg.chars.len())
            .filter(|&i| {
                !self.reg.chars[i].broken.get()
                    && (!cfg!(target_arch = "wasm32") || self.reg.showcase(i))
            })
            .collect();
        (!pool.is_empty()).then(|| pool[item % pool.len()])
    }
}
