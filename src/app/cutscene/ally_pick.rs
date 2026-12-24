use super::direction::{Actor, Beat, Effect, Role, Shot, Spot, View};
use super::{arcade, plates};
use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;

const TILES: usize = 9;
const TILE: f32 = 84.0;
const GAP: f32 = 12.0;
const STRIP_Y: f32 = 520.0;
const BUTTON: (f32, f32, f32, f32) = (430.0, 640.0, 420.0, 48.0);
const FLOOR: f32 = 470.0;

fn window(cursor: usize, slots: usize) -> std::ops::Range<usize> {
    let shown = slots.min(TILES);
    let first = cursor.saturating_sub(TILES / 2).min(slots - shown);
    first..first + shown
}

fn tile_x(slot: usize, visible: &std::ops::Range<usize>) -> f32 {
    let wide = visible.len() as f32 * (TILE + GAP) - GAP;
    (VW - wide) / 2.0 + (slot - visible.start) as f32 * (TILE + GAP)
}

fn lineup(ally: bool) -> Vec<Actor> {
    let stand = |role, x, h, flip, shadow| Actor { role, pose: 0, travel: None, at: Spot { x, y: FLOOR, h }, flip, hold: false, shadow };
    let mut cast = vec![stand(Role::Boss, 965.0, 285.0, true, true), stand(Role::Hero, 440.0, 255.0, false, false)];
    if ally {
        cast.insert(1, stand(Role::Ally, 255.0, 248.0, false, false));
    }
    cast
}

impl App {
    pub(super) fn ally_pick_screen(&mut self, cursor: usize, t: f32) {
        let candidates = self.ally_candidates();
        let slots = candidates.len() + 1;
        let cursor = cursor.min(slots - 1);
        let picked = cursor.checked_sub(1).map(|k| candidates[k]);
        let t = t + get_frame_time();
        self.draw_ally_lineup(picked, t);
        let visible = window(cursor, slots);
        self.draw_ally_strip(&candidates, cursor, &visible);
        let label = match picked {
            Some(i) => format!("{} {}", tr3("LUTAR COM", "FIGHT WITH", "PELEAR CON"), self.reg.chars[i].name.to_uppercase()),
            None => tr3("LUTAR SEM AJUDA", "FIGHT WITHOUT HELP", "PELEAR SIN AYUDA").to_string(),
        };
        let (x, y, w, h) = BUTTON;
        let color = picked.map_or(hex("#ffcc33"), |i| super::stagecraft::light(rgb(self.reg.chars[i].color)));
        self.slanted_button(BUTTON, &label, color, 0.5 + 0.5 * (self.ui.t * 3.0).sin());
        self.ui.text(
            tr3("Esq/Dir escolhe · Enter/A confirma · Esc/B luta sem ajuda", "Left/Right chooses · Enter/A confirms · Esc/B fights without help", "Izq/Der elige · Enter/A confirma · Esc/B pelea sin ayuda"),
            VW / 2.0,
            708.0,
            14.0,
            alpha(WHITE, 0.75),
            Align::Center,
            false,
        );
        let touched = visible.clone().find(|&slot| self.tapped_in(tile_x(slot, &visible), STRIP_Y, TILE, TILE));
        let next = if self.c.pressed(nav::RIGHT) {
            (cursor + 1) % slots
        } else if self.c.pressed(nav::LEFT) {
            (cursor + slots - 1) % slots
        } else {
            touched.unwrap_or(cursor)
        };
        let alone = self.c.pressed(nav::BACK);
        let accept = self.c.pressed(nav::OK | nav::START) || self.tapped_in(x, y, w, h) || touched == Some(cursor);
        if alone || accept {
            self.audio.sfx("confirm");
            let pick = picked.filter(|_| !alone);
            self.answer_ally(pick);
            match pick {
                Some(_) => self.screen = Screen::Cutscene { kind: 7, page: 0, t: 0.0 },
                None => self.cutscene_done(arcade::ALLY_PICK),
            }
            return;
        }
        if next != cursor {
            self.audio.sfx("select");
        }
        self.screen = Screen::Cutscene { kind: arcade::ALLY_PICK, page: next, t };
    }

    fn draw_ally_lineup(&mut self, picked: Option<usize>, t: f32) {
        let (hero, boss) = (self.sel.0, self.sel.1);
        let cast = super::stagecraft::Cast {
            hero: self.scene_fighter(hero, self.side_pal(0), true),
            boss: self.scene_fighter(boss, self.side_pal(1), true),
            ally: picked.and_then(|i| self.scene_fighter(i, 1, true)),
        };
        let shot = Shot {
            plate: plates::set(&self.reg.chars[boss].id).arena[0],
            becomes: None,
            view: [View { x: 640.0, y: 420.0, zoom: 1.12 }, View { x: 640.0, y: 400.0, zoom: 1.04 }],
            secs: 6.0,
            cast: lineup(picked.is_some()),
            effect: Effect::Calm,
            titled: false,
        };
        let beat = Beat { kind: arcade::ALLY_PICK, page: 0, pages: 1, who: 0, turn: 0, ally: picked.is_some(), form: 1 };
        self.play_shot(&shot, &beat, &cast, t);
        let clear = Color::new(0.0, 0.0, 0.0, 0.0);
        let dark = Color::new(0.02, 0.01, 0.05, 0.94);
        self.ui.gradient_v(0.0, 0.0, VW, 170.0, dark, clear);
        self.ui.gradient_v(0.0, 430.0, VW, 90.0, clear, dark);
        self.ui.rect(0.0, 520.0, VW, 200.0, dark);
        self.ui.text(tr3("ANTES DO CHEFE FINAL", "BEFORE THE FINAL BOSS", "ANTES DEL JEFE FINAL"), VW / 2.0, 46.0, 16.0, hex("#ffcc33"), Align::Center, true);
        self.ui.text_bold(tr3("Quem luta ao seu lado?", "Who fights beside you?", "¿Quién pelea a tu lado?"), VW / 2.0, 92.0, 40.0, WHITE, BLACK, Align::Center);
        self.ui.text(
            tr3("Chame um lutador da CPU para todas as fases desta luta, ou siga sem ajuda.", "Call a CPU fighter for every phase of this battle, or go on without help.", "Llama a un luchador de la CPU para todas las fases de esta pelea, o sigue sin ayuda."),
            VW / 2.0,
            122.0,
            17.0,
            alpha(WHITE, 0.85),
            Align::Center,
            false,
        );
    }

    fn draw_ally_strip(&mut self, candidates: &[usize], cursor: usize, visible: &std::ops::Range<usize>) {
        for slot in visible.clone() {
            let x = tile_x(slot, visible);
            let hot = slot == cursor;
            let (at, size) = if hot { (x - 5.0, TILE + 10.0) } else { (x, TILE) };
            let y = STRIP_Y - (size - TILE) / 2.0;
            match slot.checked_sub(1) {
                Some(k) => self.face_tile(candidates[k], at, y, size, if hot { 1.0 } else { 0.62 }),
                None => {
                    self.ui.gradient_v(at, y, size, size, hex("#3a2d5c"), hex("#17102c"));
                    self.ui.text(tr3("SEM", "NO", "SIN"), at + size / 2.0, y + size * 0.46, 17.0, WHITE, Align::Center, true);
                    self.ui.text(tr3("AJUDA", "HELP", "AYUDA"), at + size / 2.0, y + size * 0.68, 17.0, WHITE, Align::Center, true);
                }
            }
            self.ui.rect_lines(at, y, size, size, if hot { 3.0 } else { 1.0 }, if hot { hex("#ffcc33") } else { alpha(WHITE, 0.35) });
        }
        let ends = [(visible.start > 0, tile_x(visible.start, visible) - 30.0, "<"), (visible.end <= candidates.len(), tile_x(visible.end - 1, visible) + TILE + 30.0, ">")];
        for (more, x, arrow) in ends {
            if more {
                self.ui.text(arrow, x, STRIP_Y + 54.0, 30.0, hex("#ffcc33"), Align::Center, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_always_shows_the_cursor_and_stays_on_screen() {
        for slots in [1, 2, 9, 10, 1000] {
            for cursor in [0, slots / 2, slots - 1] {
                let visible = window(cursor, slots);
                assert!(visible.contains(&cursor) && visible.end <= slots && visible.len() == slots.min(TILES));
                assert!(tile_x(visible.start, &visible) > 30.0 && tile_x(visible.end - 1, &visible) + TILE < VW - 30.0);
            }
        }
    }
}
