use super::direction::{Actor, Beat, Effect, Role, Shot, Spot, View};
use super::pick_strip::Answer;
use super::{plates, possession, stagecraft};
use crate::app::{App, Screen};
use crate::gfx::*;
use crate::i18n::{fill, tr3};
use crate::ui::*;

const FLOOR: f32 = 470.0;
const RESTING: f32 = 0.62;

fn lineup() -> Vec<Actor> {
    let stand = |role, x, h, flip| Actor {
        role,
        pose: 0,
        travel: None,
        at: Spot { x, y: FLOOR, h },
        flip,
        hold: false,
        shadow: role == Role::Boss,
    };
    vec![
        stand(Role::Boss, 1075.0, 300.0, true),
        stand(Role::Shade, 850.0, 262.0, true),
        stand(Role::Hero, 400.0, 255.0, false),
    ]
}

impl App {
    pub(super) fn champion_pick_screen(&mut self, cursor: usize, t: f32) {
        let candidates = self.ally_candidates();
        let Some(&champion) = candidates.get(cursor.min(candidates.len().saturating_sub(1))) else {
            self.cutscene_done(possession::CHALLENGER);
            return;
        };
        let cursor = cursor.min(candidates.len() - 1);
        let t = t + get_frame_time();
        self.draw_champion_lineup(champion, t);
        self.pick_strip(cursor, candidates.len(), |app, tile| {
            app.face_tile(
                candidates[tile.slot],
                tile.x,
                tile.y,
                tile.size,
                if tile.hot { 1.0 } else { RESTING },
            )
        });
        let entry = &self.reg.chars[champion];
        let label = format!(
            "{} {}",
            tr3("LUTAR COM", "FIGHT WITH", "PELEAR CON"),
            entry.name.to_uppercase()
        );
        self.pick_button(
            &label,
            stagecraft::light(rgb(entry.color)),
            tr3(
                "Esq/Dir escolhe · Enter/A confirma",
                "Left/Right chooses · Enter/A confirms",
                "Izq/Der elige · Enter/A confirma",
            ),
        );
        match self.pick_answer(cursor, candidates.len()) {
            Answer::Browse(page) => {
                self.screen = Screen::Cutscene {
                    kind: possession::CHAMPION_PICK,
                    page,
                    t,
                }
            }
            Answer::Accept => {
                self.audio.sfx("confirm");
                self.answer_champion(champion);
            }
            Answer::Back => self.audio.sfx("back"),
        }
    }

    fn draw_champion_lineup(&mut self, champion: usize, t: f32) {
        let (puppet, boss) = (self.sel.0, self.sel.1);
        let cast = super::actors::Cast {
            hero: self.scene_fighter(champion, self.side_pal(0), true),
            boss: self.scene_fighter(boss, self.side_pal(1), true),
            ally: None,
            rival: None,
            shade: self.scene_fighter(puppet, self.side_pal(0), true),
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
            cast: lineup(),
            effect: Effect::Calm,
            titled: false,
        };
        let beat = Beat {
            kind: possession::CHAMPION_PICK,
            page: 0,
            pages: 1,
            who: 0,
            turn: 0,
            ally: false,
            form: 1,
        };
        self.play_shot(&shot, &beat, &cast, t);
        let names = [
            ("hero", self.reg.chars[puppet].name.as_str()),
            ("boss", self.reg.chars[boss].name.as_str()),
        ];
        let above = fill(
            tr3(
                "{boss} CONTROLA {hero}",
                "{boss} CONTROLS {hero}",
                "{boss} CONTROLA A {hero}",
            ),
            &names,
        )
        .to_uppercase();
        let below = fill(
            tr3(
                "Primeiro você enfrenta {hero}. Depois, {hero} e {boss} ao mesmo tempo.",
                "First you face {hero}. Then {hero} and {boss} at the same time.",
                "Primero enfrentas a {hero}. Después, a {hero} y {boss} al mismo tiempo.",
            ),
            &names,
        );
        self.pick_heading(
            (
                &above,
                tr3(
                    "Quem vai libertar o seu lutador?",
                    "Who will free your fighter?",
                    "¿Quién liberará a tu luchador?",
                ),
                &below,
            ),
            WHITE,
        );
    }
}
