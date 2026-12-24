use crate::app::{App, Screen};
use crate::i18n::tr3;

#[derive(Default)]
pub struct Arena3d;

impl Arena3d {
    pub(crate) fn fighting(&self) -> bool {
        false
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn report(&self) -> String {
        "null".into()
    }
}

impl App {
    pub(crate) fn open_arena3d(&mut self) {
        self.audio.sfx("cancel");
        self.msg = tr3("Esta versão foi feita sem a Arena 3D", "This build comes without the 3D Arena", "Esta versión viene sin la Arena 3D").into();
    }

    pub(in crate::app) fn arena3d_screen(&mut self) {
        self.screen = Screen::Menu { cur: super::SLOT };
    }
}
