use super::keys;
use super::state::Page;
use super::{calls, SLOT};
use crate::app::{nav, App, Screen};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::{hex, Align, VH, VW};
use ume_arena3d::{Beat, Intent};
use ume_arena3d_view::{Cue, Framing};
use ume_shell::quad::{set_backdrop, set_post, PostParams};

impl App {
    pub(crate) fn open_arena3d(&mut self) {
        self.arena3d.page = Page::Setup { row: super::setup::ROW_GO };
        self.go(Screen::Arena3d);
    }

    pub(in crate::app) fn arena3d_screen(&mut self) {
        if !self.arena3d.ready() {
            self.arena3d_waiting();
            return;
        }
        if self.arena3d.show.is_none() {
            self.arena3d.stage(true);
        }
        match self.arena3d.page {
            Page::Setup { row } => self.arena3d_setup(row),
            Page::Fight => self.arena3d_fight(),
            Page::Paused { cur } => self.arena3d_paused(cur),
            Page::Result { cur } => self.arena3d_result(cur),
        }
    }

    fn arena3d_waiting(&mut self) {
        crate::screen_art::ScreenArt::Loading.background(&self.ui);
        let text = if self.arena3d.failed {
            tr3("Não deu para carregar a arena. Volte ao menu e tente de novo.", "The arena could not be loaded. Go back to the menu and try again.", "No se pudo cargar la arena. Vuelve al menú e inténtalo otra vez.")
        } else {
            tr3("Carregando a arena 3D", "Loading the 3D arena", "Cargando la arena 3D")
        };
        self.ui.text(text, VW / 2.0, VH / 2.0, 26.0, WHITE, Align::Center, false);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.arena3d_leave();
        }
    }

    pub(super) fn arena3d_leave(&mut self) {
        self.audio.sfx("back");
        self.arena3d.close();
        self.screen = Screen::Menu { cur: SLOT };
    }

    pub(super) fn arena3d_begin(&mut self) {
        self.audio.sfx("confirm");
        self.arena3d.stage(false);
        self.arena3d.held = u32::MAX;
        self.arena3d.pressed = 0;
        self.arena3d.page = Page::Fight;
    }

    fn framing(&self, shift: [f32; 2]) -> Framing {
        let (w, h) = window_size();
        Framing {
            aspect: w.max(1.0) / h.max(1.0),
            shift,
            shadows: crate::lite::shadows(),
            smooth_edges: self.g.post.level > 0,
            calm: crate::tweaks::current().reduce_motion,
        }
    }

    pub(super) fn arena3d_scene(&mut self, intent: Option<Intent>, shift: [f32; 2]) -> Option<Beat> {
        let framing = self.framing(shift);
        let show = self.arena3d.show.as_mut()?;
        let beat = intent.map(|intent| {
            let beat = show.bout.advance(get_frame_time(), show.theater.rail.steer(intent));
            show.theater.update(&mut show.bout, beat, framing);
            beat
        });
        set_backdrop(show.theater.stage());
        if crate::lite::scale() < 1.0 {
            set_post(Some(PostParams::default()));
        }
        beat
    }

    fn arena3d_fight(&mut self) {
        let held = self.c.player_bits(0, false);
        let pressed = held & !self.arena3d.held;
        self.arena3d.held = held;
        if self.arena3d_pause_pressed() {
            self.audio.sfx("pause");
            self.arena3d.page = Page::Paused { cur: 0 };
        }
        if pressed & keys::CAMERA != 0 {
            let camera = self.arena3d.swap_camera();
            self.arena3d.hud.say(calls::camera(camera).into(), 1.0);
            self.audio.sfx("toggle");
        }
        if let Some(show) = self.arena3d.show.as_mut().filter(|_| pressed & (keys::JUMP | keys::LIGHT) != 0) {
            show.bout.skip_entrance();
        }
        let Some(beat) = self.arena3d_scene(Some(keys::intent(held, pressed)), [0.0; 2]) else { return };
        self.arena3d_listen();
        self.arena3d_hud(beat.real);
        if let Some(winner) = self.arena3d.show.as_ref().and_then(|show| show.bout.champion) {
            self.audio.sfx(if winner == 0 { "win" } else { "defeat" });
            self.arena3d.page = Page::Result { cur: 0 };
        }
    }

    pub(super) fn arena3d_pause_pressed(&self) -> bool {
        let start = self.c.pressed(nav::START) && !is_key_down(self.c.keys.slots[0][15]) && !is_key_pressed(KeyCode::Enter) && !is_key_pressed(KeyCode::KpEnter);
        start || [KeyCode::Escape, KeyCode::P, KeyCode::Enter].into_iter().any(is_key_pressed)
    }

    fn arena3d_listen(&mut self) {
        let heroes = self.arena3d.heroes();
        let arena = &mut self.arena3d;
        let Some(show) = arena.show.as_mut() else { return };
        for call in show.bout.calls.drain(..) {
            let (text, seconds, sound) = calls::call(call);
            arena.hud.announce(text, seconds);
            self.audio.sfx(sound);
        }
        for cue in show.theater.cues.drain(..) {
            match cue {
                Cue::Sound(sfx) => self.audio.sfx(calls::sound(sfx)),
                Cue::Say(banner) => {
                    let (text, seconds) = calls::banner(banner, heroes);
                    arena.hud.say(text.into(), seconds);
                }
                Cue::Combo { hits, damage } => arena.hud.combo(hits, damage),
            }
        }
    }
}

pub fn ink() -> Color {
    hex("#f3ecd9")
}
