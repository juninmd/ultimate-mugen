use super::fight::ink;
use super::keys;
use crate::app::App;
use crate::controls::Glyphs;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly;
use crate::ui::{alpha, hex, Align, Face, VH, VW};
use ume_arena3d::{fighter::FULL_LIFE, Fighter};
use ume_arena3d_view::Hero;
use ume_engine::input::k;

const HINT_SECONDS: f32 = 14.0;

struct Line {
    text: String,
    left: f32,
    size: f32,
}

#[derive(Default)]
pub struct Hud {
    line: Option<Line>,
    combo: Option<(u32, f32, f32)>,
    lag: [f32; 2],
    age: f32,
}

impl Hud {
    pub fn say(&mut self, text: String, seconds: f32) {
        self.line = Some(Line { text, left: seconds, size: 32.0 });
    }

    pub fn announce(&mut self, text: String, seconds: f32) {
        self.line = Some(Line { text, left: seconds, size: 46.0 });
    }

    pub fn combo(&mut self, hits: u32, damage: f32) {
        if hits >= 2 {
            self.combo = Some((hits, damage, 1.3));
        }
    }

    fn tick(&mut self, dt: f32, fighters: &[Fighter; 2]) {
        self.age += dt;
        self.line = self.line.take().map(|l| Line { left: l.left - dt, ..l }).filter(|l| l.left > 0.0);
        self.combo = self.combo.map(|(h, d, left)| (h, d, left - dt)).filter(|c| c.2 > 0.0);
        for (id, lag) in self.lag.iter_mut().enumerate() {
            let life = fighters[id].hp / FULL_LIFE;
            if *lag < life {
                *lag = life;
            } else if fighters[1 - id].combo_timer <= 0.0 || life <= 0.0 {
                *lag = life.max(*lag - dt * 0.7);
            }
        }
    }
}

fn glow(hero: Hero) -> Color {
    let [r, g, b] = hero.look().glow;
    Color::new(r * 0.75, g * 0.8, b * 0.8, 1.0)
}

impl App {
    pub(super) fn arena3d_text(&self, text: &str, at: (f32, f32), size: f32, a: f32, align: Align) {
        self.ui.text(text, at.0 + 1.5, at.1 + 2.0, size, Color::new(0.04, 0.08, 0.1, 0.75 * a), align, true);
        self.ui.text(text, at.0, at.1, size, alpha(ink(), a), align, true);
    }

    pub(super) fn arena3d_shade(&self, y: f32, a: f32) {
        let (w, h) = (screen_width(), self.ui.y(y));
        poly::grad_v(&[vec2(0.0, 0.0), vec2(w, 0.0), vec2(w, h), vec2(0.0, h)], Color::new(0.03, 0.08, 0.1, a), Color::new(0.03, 0.08, 0.1, 0.0));
    }

    fn arena3d_bar(&self, side: usize, y: f32, h: f32, w: f32, fills: &[(f32, Color)]) {
        let lean = if side == 0 { h * 0.4 } else { -h * 0.4 };
        let x = |w: f32| if side == 0 { 162.0 } else { VW - 162.0 - w };
        poly::solid(&self.ui.pts(poly::slanted(x(w), y, w, h, lean)), Color::new(0.05, 0.12, 0.15, 0.72));
        for &(level, color) in fills {
            let filled = w * level.clamp(0.0, 1.0);
            if filled > h {
                poly::grad_v(&self.ui.pts(poly::slanted(x(filled), y, filled, h, lean)), poly::shade(color, 1.12), poly::shade(color, 0.86));
            }
        }
    }

    fn arena3d_side(&self, side: usize, hero: Hero, f: &Fighter, lag: f32) {
        let right = side == 1;
        let face = 144.0;
        if let Some(texture) = self.arena3d.assets.as_ref().and_then(|a| a.faces[hero as usize].as_ref()) {
            let x = if right { VW - 14.0 - face } else { 14.0 };
            let size = Some(vec2(face, face) * self.ui.s);
            draw_texture_ex(texture, self.ui.x(x), self.ui.y(4.0), WHITE, DrawTextureParams { dest_size: size, flip_x: right, linear: true, ..Default::default() });
        }
        let (edge, align, step) = if right { (VW - 164.0, Align::Right, -1.0) } else { (164.0, Align::Left, 1.0) };
        self.arena3d_text(hero.name(), (edge, 82.0), 28.0, 1.0, align);
        let name = self.ui.measure(hero.name(), 28.0, true);
        for n in 0..2 {
            let center = vec2(self.ui.x(edge + step * (name + 20.0 + n as f32 * 20.0)), self.ui.y(72.0));
            let won = f.wins > n;
            poly::solid(&poly::regular(center, 9.0 * self.ui.s, 4, 0.0), Color::new(0.05, 0.12, 0.15, 0.8));
            poly::solid(&poly::regular(center, 6.0 * self.ui.s, 4, 0.0), if won { hex("#ffcf5a") } else { Color::new(0.35, 0.5, 0.52, 0.8) });
        }
        self.arena3d_bar(side, 94.0, 18.0, 440.0, &[(lag, hex("#f7e7c0")), (f.hp / FULL_LIFE, glow(hero))]);
        let full = f.energy >= 100.0;
        let gold = if full { poly::shade(hex("#ffd45e"), 1.0 + 0.15 * (self.ui.t * 7.0).sin()) } else { hex("#e6b34a") };
        self.arena3d_bar(side, 116.0, 8.0, 270.0, &[(f.energy / 100.0, gold)]);
        self.arena3d_bar(side, 127.0, 4.0, 174.0, &[(f.guard / 100.0, hex("#cfe9ee"))]);
    }

    pub(super) fn arena3d_hud(&mut self, dt: f32) {
        let heroes = self.arena3d.heroes();
        let mut hud = std::mem::take(&mut self.arena3d.hud);
        if let Some(show) = &self.arena3d.show {
            let world = &show.bout.world;
            hud.tick(dt, &world.fighters);
            self.arena3d_shade(160.0, 0.5);
            for (side, hero) in heroes.into_iter().enumerate() {
                self.arena3d_side(side, hero, &world.fighters[side], hud.lag[side]);
            }
            let clock = if world.ring.training { "\u{221e}".to_string() } else { (world.time.max(0.0).ceil() as i32).to_string() };
            self.arena3d_text(&clock, (VW / 2.0, 66.0), 46.0, 1.0, Align::Center);
        }
        self.arena3d_messages(&hud);
        self.arena3d_hints(hud.age);
        self.arena3d.hud = hud;
    }

    fn arena3d_messages(&self, hud: &Hud) {
        if let Some(line) = &hud.line {
            let a = (line.left * 5.0).min(1.0);
            for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 3.0)] {
                self.ui.text(&line.text, VW / 2.0 + dx, 212.0 + dy, line.size, Color::new(0.04, 0.08, 0.1, 0.7 * a), Align::Center, true);
            }
            self.ui.text(&line.text, VW / 2.0, 212.0, line.size, alpha(ink(), a), Align::Center, true);
        }
        if let Some((hits, damage, left)) = hud.combo {
            let a = (left * 4.0).min(1.0);
            self.arena3d_text(&hits.to_string(), (60.0, 300.0), 62.0, a, Align::Left);
            let damage = damage.round() as i32;
            let text = tr3(&format!("golpes, {damage} de dano"), &format!("hits, {damage} damage"), &format!("golpes, {damage} de daño")).to_string();
            self.arena3d_text(&text, (62.0, 326.0), 20.0, a, Align::Left);
        }
    }

    pub(super) fn arena3d_controls(&self) -> Vec<(Face, &'static str)> {
        let pad = matches!(self.c.glyphs, Glyphs::Pad(_));
        let chip = |text| Face::chip(text, hex("#3b3552"));
        let face = |bit| self.c.face(bit);
        vec![
            (face(keys::LIGHT), tr3("golpe", "strike", "golpe")),
            (face(keys::HEAVY), tr3("pesado", "heavy", "fuerte")),
            (face(keys::WAVE), tr3("onda", "wave", "onda")),
            (face(keys::JUMP), tr3("pulo", "jump", "salto")),
            (if pad { chip("RB") } else { face(k::Z) }, tr3("esquiva", "dodge", "esquiva")),
            (if pad { chip("LB") } else { face(k::C) }, tr3("defesa", "guard", "defensa")),
            (if pad { chip("RT") } else { face(k::D2) }, tr3("especial", "special", "especial")),
            (face(keys::CAMERA), tr3("câmera", "camera", "cámara")),
        ]
    }

    fn arena3d_hints(&self, age: f32) {
        if self.c.glyphs == Glyphs::Touch || age > HINT_SECONDS {
            return;
        }
        let items = self.arena3d_controls();
        let width = |label: &str| 40.0 + self.ui.measure(label, 19.0, false) + 18.0;
        let total: f32 = items.iter().map(|(_, label)| width(label)).sum();
        let mut x = (VW - total) / 2.0;
        self.ui.rect(x - 16.0, VH - 44.0, total + 20.0, 34.0, Color::new(0.03, 0.08, 0.1, 0.45));
        for (face, label) in items {
            let w = self.ui.face(face, x, VH - 15.0, 24.0);
            self.ui.text(label, x + w + 6.0, VH - 20.0, 19.0, ink(), Align::Left, false);
            x += width(label);
        }
    }
}
