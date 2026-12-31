use super::online_match::{online_side, room, update_room};
use super::online_note::{parse_note, pick_note, Note};
use super::*;
use crate::i18n::tr3;

const CARD_W: f32 = 440.0;
const CARD_H: f32 = 400.0;
const CARD_Y: f32 = 140.0;
const ARROW: f32 = 56.0;

impl App {
    pub(super) fn online_lobby(
        &mut self,
        pick: &mut usize,
        ready: &mut bool,
    ) -> Option<([String; 2], String)> {
        let fighters = self.online_fighters();
        if fighters.is_empty() {
            self.ui.text(
                crate::i18n::t("common.loading"),
                VW / 2.0,
                360.0,
                24.0,
                WHITE,
                Align::Center,
                true,
            );
            return None;
        }
        if !fighters.contains(pick) {
            *pick = fighters[0];
        }
        let mut go = None;
        for text in crate::web_online::inbox() {
            match parse_note(&text) {
                Some(Note::Pick { fighter, ready }) => update_room(|r| {
                    r.remote = Some(fighter);
                    r.remote_ready = ready;
                }),
                Some(Note::Go { fighters, stage }) if online_side() == 1 => {
                    go = Some((fighters, stage))
                }
                _ => {}
            }
        }
        let step = i32::from(self.c.pressed(nav::RIGHT)) - i32::from(self.c.pressed(nav::LEFT));
        let left = (VW / 2.0 - CARD_W - 30.0, CARD_Y);
        let (prev, next) = (
            self.online_arrow(left.0 + 16.0, "<"),
            self.online_arrow(left.0 + CARD_W - ARROW - 16.0, ">"),
        );
        let step = step + i32::from(next) - i32::from(prev);
        if step != 0 && !*ready {
            let at = fighters.iter().position(|f| f == pick).unwrap_or(0) as i32;
            *pick = fighters[(at + step).rem_euclid(fighters.len() as i32) as usize];
            self.audio.sfx("select");
        }
        let button = (VW / 2.0 - 190.0, 580.0, 380.0, 70.0);
        let label = if *ready {
            tr3("CANCELAR (ENTER)", "CANCEL (ENTER)", "CANCELAR (ENTER)")
        } else {
            tr3("PRONTO (ENTER)", "READY (ENTER)", "LISTO (ENTER)")
        };
        self.ui
            .adapted_button(button.0, button.1, button.2, button.3, label, true);
        if self.c.pressed(nav::OK | nav::START)
            || self.clicked_rect(button.0, button.1, button.2, button.3)
        {
            *ready = !*ready;
            self.audio.sfx(if *ready { "confirm" } else { "back" });
        }
        let id = self.reg.chars[*pick].id.clone();
        if room().announced != Some((*pick, *ready)) {
            crate::web_online::post(&pick_note(&id, *ready));
            update_room(|r| r.announced = Some((*pick, *ready)));
        }
        let r = room();
        let theirs = r.remote.as_deref().and_then(|id| self.fighter_by_id(id));
        self.online_card(left.0, tr3("VOCÊ", "YOU", "TÚ"), Some(*pick), *ready, false);
        self.online_card(
            VW / 2.0 + 30.0,
            tr3("ADVERSÁRIO", "OPPONENT", "RIVAL"),
            theirs,
            r.remote_ready,
            true,
        );
        if online_side() == 0 && *ready && r.remote_ready && go.is_none() {
            go = self.online_host_go(*pick);
        }
        go
    }

    fn online_arrow(&self, x: f32, glyph: &str) -> bool {
        let y = CARD_Y + CARD_H / 2.0 - ARROW / 2.0;
        let hot = self.hover_rect(x, y, ARROW, ARROW);
        self.ui.adapted_plate(
            x,
            y,
            ARROW,
            ARROW,
            Some(alpha(hex("#22e8ff"), if hot { 0.8 } else { 0.35 })),
        );
        self.ui.text(
            glyph,
            x + ARROW / 2.0,
            y + 38.0,
            28.0,
            WHITE,
            Align::Center,
            true,
        );
        self.clicked_rect(x, y, ARROW, ARROW)
    }

    fn online_card(
        &mut self,
        x: f32,
        title: &str,
        fighter: Option<usize>,
        ready: bool,
        mirror: bool,
    ) {
        crate::menu_art::glass(&self.ui, x, CARD_Y, CARD_W, CARD_H, 1.0);
        self.ui.text(
            title,
            x + CARD_W / 2.0,
            CARD_Y + 36.0,
            22.0,
            hex("#c9c2e2"),
            Align::Center,
            true,
        );
        let Some(i) = fighter else {
            self.ui.text(
                if room().remote.is_some() {
                    tr3(
                        "VOCÊ NÃO TEM ESTE LUTADOR",
                        "YOU DO NOT HAVE THIS FIGHTER",
                        "NO TIENES ESTE LUCHADOR",
                    )
                } else {
                    tr3("ESCOLHENDO…", "CHOOSING…", "ELIGIENDO…")
                },
                x + CARD_W / 2.0,
                CARD_Y + CARD_H / 2.0,
                22.0,
                hex("#ffcc33"),
                Align::Center,
                true,
            );
            return;
        };
        let def = match self.reg.chars[i].peek(1) {
            Some(d) => Some(d),
            None if !self.reg.chars[i].broken.get() => self.reg.chars[i].load_preview(1).ok(),
            None => None,
        };
        let cx = x + CARD_W / 2.0;
        let feet = CARD_Y + CARD_H - 70.0;
        glow(
            self.ui.x(cx),
            self.ui.y(feet - 120.0),
            200.0 * self.ui.s,
            alpha(rgb(self.reg.chars[i].color), 0.45),
        );
        if let Some(d) = def {
            let t = self.preview_t;
            self.draw_char_fit(&d, 0, t, cx, feet, 300.0, 260.0, mirror);
        }
        let name = self.reg.chars[i].name.to_uppercase();
        self.ui.text(
            &name,
            cx,
            CARD_Y + CARD_H - 26.0,
            26.0,
            WHITE,
            Align::Center,
            true,
        );
        if ready {
            self.ui.adapted_plate(
                x + CARD_W - 150.0,
                CARD_Y + 54.0,
                130.0,
                36.0,
                Some(hex("#38d996")),
            );
            self.ui.text(
                tr3("PRONTO", "READY", "LISTO"),
                x + CARD_W - 85.0,
                CARD_Y + 79.0,
                18.0,
                BLACK,
                Align::Center,
                true,
            );
        }
    }
}
