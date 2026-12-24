use super::calls;
use super::fight::ink;
use super::state::Page;
use crate::app::{nav, App};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::{Align, VH, VW};

const W: f32 = 420.0;
const ROW: f32 = 58.0;

impl App {
    fn arena3d_card(&mut self, title: &str, options: &[&str], mut cur: usize) -> (usize, Option<usize>) {
        let h = 104.0 + options.len() as f32 * ROW;
        let (x, y) = ((VW - W) / 2.0, (VH - h) / 2.0 + 20.0);
        self.ui.adapted_modal(x, y, W, h, VW, VH);
        self.ui.text(title, VW / 2.0, y + 52.0, self.fit_size(title, 30.0, 18.0, W - 40.0), ink(), Align::Center, true);
        let step = i32::from(self.c.pressed(nav::DOWN)) - i32::from(self.c.pressed(nav::UP));
        if step != 0 {
            cur = (cur as i32 + step).rem_euclid(options.len() as i32) as usize;
            self.audio.sfx("select");
        }
        let mut chosen = self.c.pressed(nav::OK).then_some(cur);
        for (i, label) in options.iter().enumerate() {
            let (bx, by, bw, bh) = (x + 40.0, y + 84.0 + i as f32 * ROW, W - 80.0, 46.0);
            if mouse_delta_position().length() > 0.0 && self.hover_rect(bx, by, bw, bh) {
                cur = i;
            }
            if self.clicked_rect(bx, by, bw, bh) {
                (cur, chosen) = (i, Some(i));
            }
            self.ui.adapted_button(bx, by, bw, bh, label, cur == i);
        }
        (cur, chosen)
    }

    pub(super) fn arena3d_paused(&mut self, cur: usize) {
        let resume = self.arena3d_pause_pressed() && !is_key_pressed(KeyCode::Enter);
        self.arena3d_scene(None, [0.0; 2]);
        self.arena3d_hud(0.0);
        let title = tr3("Pausa", "Paused", "Pausa");
        let options = [
            tr3("Continuar", "Resume", "Continuar"),
            tr3("Trocar câmera", "Switch camera", "Cambiar cámara"),
            tr3("Recomeçar", "Restart", "Reiniciar"),
            tr3("Sair da luta", "Leave the fight", "Salir de la pelea"),
        ];
        let (cur, chosen) = self.arena3d_card(title, &options, cur);
        self.arena3d.page = Page::Paused { cur };
        match chosen {
            _ if resume => self.arena3d_resume(),
            Some(0) => self.arena3d_resume(),
            Some(1) => {
                let camera = self.arena3d.swap_camera();
                self.arena3d.hud.say(calls::camera(camera).into(), 1.0);
                self.arena3d_resume();
            }
            Some(2) => self.arena3d_begin(),
            Some(_) => self.arena3d_to_setup(),
            None => {}
        }
    }

    fn arena3d_resume(&mut self) {
        self.audio.sfx("select");
        self.arena3d.held = u32::MAX;
        self.arena3d.page = Page::Fight;
    }

    fn arena3d_to_setup(&mut self) {
        self.audio.sfx("back");
        self.arena3d.show = None;
        self.arena3d.page = Page::Setup { row: super::setup::ROW_GO };
    }

    pub(super) fn arena3d_result(&mut self, cur: usize) {
        self.arena3d_scene(Some(Default::default()), [0.0; 2]);
        let winner = self.arena3d.show.as_ref().and_then(|show| show.bout.champion).unwrap_or(0);
        let title = if winner == 0 {
            tr3("Você venceu a luta", "You won the match", "Ganaste la pelea").to_string()
        } else {
            let name = self.arena3d.heroes()[1].name();
            tr3(&format!("{name} venceu a luta"), &format!("{name} won the match"), &format!("{name} ganó la pelea")).to_string()
        };
        let options = [
            tr3("Lutar de novo", "Fight again", "Pelear otra vez"),
            tr3("Trocar lutador", "Change fighter", "Cambiar luchador"),
            tr3("Voltar ao menu", "Back to the menu", "Volver al menú"),
        ];
        let (cur, chosen) = self.arena3d_card(&title, &options, cur);
        self.arena3d.page = Page::Result { cur };
        match chosen {
            Some(0) => self.arena3d_begin(),
            Some(1) => self.arena3d_to_setup(),
            Some(_) => self.arena3d_leave(),
            None => {}
        }
    }
}
