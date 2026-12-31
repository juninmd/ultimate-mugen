use super::direction::{Actor, Beat, Effect, Role, Shot, Spot, View};
use super::pick_strip::{Answer, Tile};
use super::{arcade, plates};
use crate::app::{App, Screen};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;

const FLOOR: f32 = 470.0;

fn lineup(ally: bool) -> Vec<Actor> {
    let stand = |role, x, h, flip, shadow| Actor {
        role,
        pose: 0,
        travel: None,
        at: Spot { x, y: FLOOR, h },
        flip,
        hold: false,
        shadow,
    };
    let mut cast = vec![
        stand(Role::Boss, 965.0, 285.0, true, true),
        stand(Role::Hero, 440.0, 255.0, false, false),
    ];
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
        self.pick_strip(cursor, slots, |app, tile| app.ally_tile(tile, &candidates));
        let label = match picked {
            Some(i) => format!(
                "{} {}",
                tr3("LUTAR COM", "FIGHT WITH", "PELEAR CON"),
                self.reg.chars[i].name.to_uppercase()
            ),
            None => tr3("LUTAR SEM AJUDA", "FIGHT WITHOUT HELP", "PELEAR SIN AYUDA").to_string(),
        };
        let color = picked.map_or(hex("#ffcc33"), |i| {
            super::stagecraft::light(rgb(self.reg.chars[i].color))
        });
        self.pick_button(
            &label,
            color,
            tr3(
                "Esq/Dir escolhe · Enter/A confirma · Esc/B luta sem ajuda",
                "Left/Right chooses · Enter/A confirms · Esc/B fights without help",
                "Izq/Der elige · Enter/A confirma · Esc/B pelea sin ayuda",
            ),
        );
        let pick = match self.pick_answer(cursor, slots) {
            Answer::Browse(page) => {
                self.screen = Screen::Cutscene {
                    kind: arcade::ALLY_PICK,
                    page,
                    t,
                };
                return;
            }
            Answer::Accept => picked,
            Answer::Back => None,
        };
        self.audio.sfx("confirm");
        self.answer_ally(pick);
        match pick {
            Some(_) => {
                self.screen = Screen::Cutscene {
                    kind: 7,
                    page: 0,
                    t: 0.0,
                }
            }
            None => self.cutscene_done(arcade::ALLY_PICK),
        }
    }

    fn draw_ally_lineup(&mut self, picked: Option<usize>, t: f32) {
        let (hero, boss) = (self.sel.0, self.sel.1);
        let cast = super::actors::Cast {
            hero: self.scene_fighter(hero, self.side_pal(0), true),
            boss: self.scene_fighter(boss, self.side_pal(1), true),
            ally: picked.and_then(|i| self.scene_fighter(i, 1, true)),
            rival: None,
            shade: None,
        };
        let shot = Shot {
            plate: plates::set(&self.reg.chars[boss].id).arena[0],
            becomes: None,
            view: [
                View {
                    x: 640.0,
                    y: 420.0,
                    zoom: 1.12,
                },
                View {
                    x: 640.0,
                    y: 400.0,
                    zoom: 1.04,
                },
            ],
            secs: 6.0,
            cast: lineup(picked.is_some()),
            effect: Effect::Calm,
            titled: false,
        };
        let beat = Beat {
            kind: arcade::ALLY_PICK,
            page: 0,
            pages: 1,
            who: 0,
            turn: 0,
            ally: picked.is_some(),
            form: 1,
        };
        self.play_shot(&shot, &beat, &cast, t);
        self.pick_heading(
            (
                tr3("ANTES DO CHEFE FINAL", "BEFORE THE FINAL BOSS", "ANTES DEL JEFE FINAL"),
                tr3("Quem luta ao seu lado?", "Who fights beside you?", "¿Quién pelea a tu lado?"),
                tr3("Chame um lutador da CPU para todas as fases desta luta, ou siga sem ajuda.", "Call a CPU fighter for every phase of this battle, or go on without help.", "Llama a un luchador de la CPU para todas las fases de esta pelea, o sigue sin ayuda."),
            ),
            WHITE,
        );
    }

    fn ally_tile(&mut self, tile: &Tile, candidates: &[usize]) {
        let Tile { x, y, size, .. } = *tile;
        match tile.slot.checked_sub(1) {
            Some(k) => self.face_tile(candidates[k], x, y, size, if tile.hot { 1.0 } else { 0.62 }),
            None => {
                self.ui
                    .gradient_v(x, y, size, size, hex("#3a2d5c"), hex("#17102c"));
                self.ui.text(
                    tr3("SEM", "NO", "SIN"),
                    x + size / 2.0,
                    y + size * 0.46,
                    17.0,
                    WHITE,
                    Align::Center,
                    true,
                );
                self.ui.text(
                    tr3("AJUDA", "HELP", "AYUDA"),
                    x + size / 2.0,
                    y + size * 0.68,
                    17.0,
                    WHITE,
                    Align::Center,
                    true,
                );
            }
        }
    }
}
