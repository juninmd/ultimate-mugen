use super::direction::{Actor, Beat, Effect, Role, Shot, Spot, View};
use super::pick_strip::Answer;
use super::{arcade, plates, stagecraft};
use crate::app::{App, Screen};
use crate::gfx::*;
use crate::i18n::{stage_names, tr3};
use crate::ui::*;

const FLOOR: f32 = 470.0;
const RESTING: f32 = 0.62;

fn lineup(mate: bool) -> Vec<Actor> {
    let stand = |role, x, h, flip| Actor { role, pose: 0, travel: None, at: Spot { x, y: FLOOR, h }, flip, hold: false, shadow: false };
    let mut cast = vec![stand(Role::Boss, 900.0, 300.0, true), stand(Role::Hero, 400.0, 245.0, false)];
    if mate {
        cast.insert(1, stand(Role::Ally, 225.0, 238.0, false));
    }
    cast
}

fn battle_line(boss: &str) -> String {
    let arena = stage_names::shown(crate::boss::final_arena(boss, 1).name);
    match crate::boss::phases(boss) {
        1 => format!("{arena} · {}", tr3("1 fase", "1 phase", "1 fase")),
        many => format!("{arena} · {many} {}", tr3("fases, com transformações", "phases, with transformations", "fases, con transformaciones")),
    }
}

impl App {
    pub(super) fn boss_pick_screen(&mut self, cursor: usize, t: f32) {
        let mate = self.boss_pick_mate();
        let bosses = self.final_bosses(self.sel.0, mate);
        if bosses.is_empty() {
            self.leave_boss_pick();
            return;
        }
        let cursor = cursor.min(bosses.len() - 1);
        let boss = bosses[cursor];
        let t = t + get_frame_time();
        self.draw_boss_lineup(boss, mate, t);
        let villain = self.main_villain(&bosses);
        self.pick_strip(cursor, bosses.len(), |app, tile| {
            let index = bosses[tile.slot];
            app.face_tile(index, tile.x, tile.y, tile.size, if tile.hot { 1.0 } else { RESTING });
            if Some(index) == villain {
                app.ui.text(tr3("VILÃO ATUAL", "MAIN VILLAIN", "VILLANO ACTUAL"), tile.x + tile.size / 2.0, 625.0, 11.0, hex("#ffcc33"), Align::Center, true);
            }
        });
        let label = format!("{} {}", tr3("ENFRENTAR", "FACE", "ENFRENTAR A"), self.reg.chars[boss].name.to_uppercase());
        self.pick_button(
            &label,
            stagecraft::light(rgb(self.reg.chars[boss].color)),
            tr3("Esq/Dir escolhe · Enter/A confirma · Esc/B volta aos lutadores", "Left/Right chooses · Enter/A confirms · Esc/B goes back to the fighters", "Izq/Der elige · Enter/A confirma · Esc/B vuelve a los luchadores"),
        );
        match self.pick_answer(cursor, bosses.len()) {
            Answer::Browse(page) => self.screen = Screen::Cutscene { kind: arcade::BOSS_PICK, page, t },
            Answer::Accept => {
                self.audio.sfx("confirm");
                plates::release();
                self.arcade_climb(self.sel.0, mate, Some(boss));
            }
            Answer::Back => {
                self.audio.sfx("back");
                plates::release();
                self.leave_boss_pick();
            }
        }
    }

    fn draw_boss_lineup(&mut self, boss: usize, mate: Option<usize>, t: f32) {
        let cast = stagecraft::Cast {
            hero: self.scene_fighter(self.sel.0, self.side_pal(0), true),
            boss: self.scene_fighter(boss, self.side_pal(1), true),
            ally: mate.and_then(|i| self.scene_fighter(i, self.side_pal(1), true)),
        };
        let entry = &self.reg.chars[boss];
        let (name, line, color) = (entry.name.to_uppercase(), battle_line(&entry.id), rgb(entry.color));
        let shot = Shot {
            plate: plates::set(&entry.id).arena[0],
            becomes: None,
            view: [View { x: 640.0, y: 420.0, zoom: 1.12 }, View { x: 640.0, y: 400.0, zoom: 1.04 }],
            secs: 6.0,
            cast: lineup(mate.is_some()),
            effect: Effect::Calm,
            titled: false,
        };
        let beat = Beat { kind: arcade::BOSS_PICK, page: 0, pages: 1, who: 0, turn: 0, ally: mate.is_some(), form: 1 };
        self.play_shot(&shot, &beat, &cast, t);
        self.pick_heading((tr3("ESCOLHA O CHEFE FINAL", "CHOOSE THE FINAL BOSS", "ELIGE AL JEFE FINAL"), &name, &line), stagecraft::light(color));
    }
}
