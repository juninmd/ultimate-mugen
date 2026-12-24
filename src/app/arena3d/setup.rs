use super::calls;
use super::fight::ink;
use super::state::Page;
use crate::app::{nav, App};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::{alpha, hex, Align, VH, VW};
use ume_arena3d::{Intent, Level};
use ume_arena3d_view::{Hero, Mode};

const HERO: usize = 0;
const LEVEL: usize = 1;
const CAMERA: usize = 2;
pub(super) const ROW_GO: usize = 3;
const X: f32 = 56.0;
const W: f32 = 520.0;
const LEVELS: [Level; 4] = [Level::Training, Level::Easy, Level::Normal, Level::Hard];
const MODES: [Mode; 2] = [Mode::Behind, Mode::Side];
const SCENE_SHIFT: [f32; 2] = [0.38, 0.0];

fn step<T: PartialEq + Copy>(values: &[T], now: T, dir: i32) -> T {
    let at = values.iter().position(|v| *v == now).unwrap_or(0) as i32;
    values[(at + dir).rem_euclid(values.len() as i32) as usize]
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Training => tr3("Treino", "Training", "Práctica"),
        Level::Easy => tr3("Fácil", "Easy", "Fácil"),
        Level::Normal => "Normal",
        Level::Hard => tr3("Difícil", "Hard", "Difícil"),
    }
}

impl App {
    fn arena3d_label(&self, text: &str, y: f32, active: bool) {
        let color = if active { hex("#ffcc33") } else { hex("#c9c2e2") };
        self.ui.text(text, X + 24.0, y, 20.0, color, Align::Left, true);
    }

    fn arena3d_chips(&self, y: f32, labels: &[&str], on: usize) -> Option<usize> {
        let gap = 10.0;
        let w = (W - 48.0 - gap * (labels.len() - 1) as f32) / labels.len() as f32;
        let mut picked = None;
        for (i, label) in labels.iter().enumerate() {
            let (x, h) = (X + 24.0 + i as f32 * (w + gap), 44.0);
            let tint = if i == on {
                Some(crate::tweaks::accent(0.9))
            } else {
                self.hover_rect(x, y, w, h).then_some(Color::new(1.0, 1.0, 1.0, 0.22))
            };
            self.ui.adapted_plate(x, y, w, h, tint);
            self.ui.text(label, x + w / 2.0, y + 29.0, self.fit_size(label, 20.0, 13.0, w - 16.0), if i == on { BLACK } else { WHITE }, Align::Center, true);
            if self.clicked_rect(x, y, w, h) {
                picked = Some(i);
            }
        }
        picked
    }

    fn arena3d_heroes(&self, y: f32, chosen: Hero) -> Option<Hero> {
        let (w, h) = ((W - 58.0) / 2.0, 150.0);
        let mut picked = None;
        for (i, hero) in Hero::ALL.into_iter().enumerate() {
            let x = X + 24.0 + i as f32 * (w + 10.0);
            let on = hero == chosen;
            let [r, g, b] = hero.look().glow;
            let tint = if on { Color::new(r * 0.55, g * 0.55, b * 0.55, 0.95) } else { Color::new(0.16, 0.13, 0.27, 0.9) };
            self.ui.adapted_plate(x, y, w, h, Some(tint));
            if let Some(face) = self.arena3d.assets.as_ref().and_then(|a| a.faces[hero as usize].as_ref()) {
                let tone = if on { WHITE } else { alpha(WHITE, 0.6) };
                draw_texture_ex(face, self.ui.x(x + 8.0), self.ui.y(y + 8.0), tone, DrawTextureParams { dest_size: Some(vec2(104.0, 104.0) * self.ui.s), linear: true, ..Default::default() });
            }
            self.ui.text(hero.name(), x + w - 14.0, y + 64.0, 26.0, ink(), Align::Right, true);
            let special = calls::special(hero);
            self.ui.text(special, x + w - 14.0, y + 90.0, self.fit_size(special, 17.0, 11.0, w - 122.0), hex("#ffcf5a"), Align::Right, false);
            let title = calls::title(hero);
            self.ui.text(title, x + w / 2.0, y + 138.0, self.fit_size(title, 17.0, 11.0, w - 20.0), hex("#d9d3ee"), Align::Center, false);
            if self.clicked_rect(x, y, w, h) {
                picked = Some(hero);
            }
        }
        picked
    }

    pub(super) fn arena3d_setup(&mut self, mut row: usize) {
        self.arena3d_scene(Some(Intent::default()), SCENE_SHIFT);
        if let Some(show) = self.arena3d.show.as_mut() {
            show.theater.cues.clear();
            show.bout.calls.clear();
        }
        let before = (self.arena3d.choice, row);
        let mut choice = self.arena3d.choice;
        self.arena3d_shade(150.0, 0.6);
        self.arena3d_text(tr3("ARENA 3D", "3D ARENA", "ARENA 3D"), (X, 84.0), 52.0, 1.0, Align::Left);
        self.arena3d_text(tr3("Olho da Maré", "Eye of the Tide", "Ojo de la Marea"), (VW - X, 84.0), 26.0, 1.0, Align::Right);
        crate::menu_art::glass(&self.ui, X, 136.0, W, 492.0, 1.4);
        self.arena3d_label(tr3("SEU LUTADOR", "YOUR FIGHTER", "TU LUCHADOR"), 168.0, row == HERO);
        if let Some(hero) = self.arena3d_heroes(182.0, choice.hero) {
            (choice.hero, row) = (hero, HERO);
        }
        self.arena3d_label(tr3("RIVAL", "RIVAL", "RIVAL"), 368.0, row == LEVEL);
        let at = LEVELS.iter().position(|l| *l == choice.level).unwrap_or(0);
        if let Some(i) = self.arena3d_chips(380.0, &LEVELS.map(level_name), at) {
            (choice.level, row) = (LEVELS[i], LEVEL);
        }
        self.arena3d_label(tr3("CÂMERA (TROCA NA LUTA)", "CAMERA (SWITCH IN THE FIGHT)", "CÁMARA (CAMBIA EN LA PELEA)"), 460.0, row == CAMERA);
        let names = [tr3("Atrás do lutador", "Behind the fighter", "Detrás del luchador"), tr3("Lateral", "Side", "Lateral")];
        if let Some(i) = self.arena3d_chips(472.0, &names, usize::from(choice.camera == Mode::Side)) {
            (choice.camera, row) = (MODES[i], CAMERA);
        }
        let vertical = i32::from(self.c.pressed(nav::DOWN)) - i32::from(self.c.pressed(nav::UP));
        row = (row as i32 + vertical).clamp(0, ROW_GO as i32) as usize;
        let side = i32::from(self.c.pressed(nav::RIGHT)) - i32::from(self.c.pressed(nav::LEFT));
        if side != 0 {
            match row {
                HERO => choice.hero = choice.hero.other(),
                LEVEL => choice.level = step(&LEVELS, choice.level, side),
                CAMERA => choice.camera = step(&MODES, choice.camera, side),
                _ => {}
            }
        }
        if (choice, row) != before {
            self.audio.sfx("select");
        }
        let recast = choice.hero != self.arena3d.choice.hero;
        self.arena3d.choice = choice;
        if recast {
            self.arena3d.stage(true);
        }
        let (gx, gy, gw, gh) = (X + 24.0, 546.0, W - 48.0, 60.0);
        self.ui.adapted_button(gx, gy, gw, gh, tr3("LUTAR", "FIGHT", "PELEAR"), row == ROW_GO || self.hover_rect(gx, gy, gw, gh));
        self.arena3d.page = Page::Setup { row };
        let hint = tr3(
            "Ande livre em volta do rival. Quem vencer dois rounds leva a luta.",
            "Move freely around your rival. The first to win two rounds takes the match.",
            "Muévete libre alrededor del rival. Quien gane dos rounds se lleva la pelea.",
        );
        self.arena3d_text(hint, (X, VH - 52.0), 20.0, 1.0, Align::Left);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.arena3d_leave();
        } else if self.clicked_rect(gx, gy, gw, gh) || (self.c.pressed(nav::OK | nav::START) && row == ROW_GO) {
            self.arena3d_begin();
        } else if self.c.pressed(nav::OK) {
            self.arena3d.page = Page::Setup { row: row + 1 };
        }
    }
}
