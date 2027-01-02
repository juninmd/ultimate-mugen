use crate::app::{alpha, App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::rivalry::{self, Bond};
use crate::ui::*;

pub(crate) const RIVAL_AFTER: u8 = 66;

#[derive(Clone, Debug)]
pub(crate) struct RivalAfter {
    pub hero: String,
    pub rival: String,
    pub hero_name: String,
    pub rival_name: String,
    pub hero_won: bool,
    pub debt: u8,
    pub vow: u8,
    pub affinity: i16,
    pub next: RivalNext,
}

#[derive(Clone, Debug)]
pub(crate) enum RivalNext {
    Continue {
        index: usize,
        is_boss: bool,
        boss_count: usize,
    },
    Ending,
    Results {
        winner: usize,
        cur: usize,
    },
}

fn slot(index: usize) -> Rect {
    let (w, h) = (560.0, 84.0);
    let x = 1194.0 - w;
    let y = 500.0 - (2 - index) as f32 * 98.0;
    Rect::new(x, y, w, h)
}

#[path = "rivalry_start.rs"]
mod start;
#[path = "rivalry_vendetta.rs"]
mod vendetta;

impl App {
    pub(in crate::app) fn rivalry_choice_screen(&mut self, kind: u8, cursor: usize, t: f32) {
        let Some(pending) = self.arcade.as_ref().and_then(|r| r.rivalry_after.clone()) else {
            self.cutscene_done(kind);
            return;
        };
        let mut t = t + get_frame_time();
        let cursor = cursor.min(2);
        let record = rivalry::record_for(&pending.hero, &pending.rival);
        let reaction = rivalry::reaction::post_reaction(
            &record,
            pending.hero_won,
            &pending.hero_name,
            &pending.rival_name,
        );
        let prompt = rivalry::reaction::post_prompt(&pending.hero_name, &pending.rival_name);
        let options = [
            (
                Bond::Respect,
                rivalry::reaction::choice_respect().to_string(),
            ),
            (Bond::Grudge, rivalry::reaction::choice_defy().to_string()),
            (
                Bond::Neutral,
                rivalry::reaction::choice_silent().to_string(),
            ),
        ];

        self.ui
            .rect(0.0, 0.0, VW, VH, Color::new(0.05, 0.03, 0.10, 1.0));
        let rival_idx = (0..self.reg.chars.len())
            .find(|&i| crate::boss::clean_id(&self.reg.chars[i].id) == pending.rival)
            .unwrap_or(self.sel.1);
        let accent = rgb(self.reg.chars[rival_idx].color);
        self.ui.text(
            tr3("RIVALIDADE", "RIVALRY", "RIVALIDAD"),
            64.0,
            84.0,
            34.0,
            accent,
            Align::Left,
            true,
        );
        self.ui
            .text(&prompt, 64.0, 132.0, 24.0, WHITE, Align::Left, false);
        self.ui.text(
            &reaction,
            64.0,
            188.0,
            28.0,
            hex("#f0e6d2"),
            Align::Left,
            false,
        );

        self.draw_rival_vendetta(&pending, &record);

        for (i, (_, label)) in options.iter().enumerate() {
            let r = slot(i);
            let hot = i == cursor;
            let reach = if hot { 18.0 } else { 0.0 };
            let x = r.x - reach;
            let w = r.w + reach;
            let bgc = if hot {
                Color::new(0.18, 0.12, 0.28, 0.96)
            } else {
                Color::new(0.08, 0.06, 0.14, 0.90)
            };
            self.ui.rect(x, r.y, w, r.h, bgc);
            self.ui.rect_lines(
                x,
                r.y,
                w,
                r.h,
                if hot { 3.0 } else { 2.0 },
                if hot { accent } else { alpha(accent, 0.55) },
            );
            let col = if hot {
                WHITE
            } else {
                Color::new(0.85, 0.82, 0.78, 1.0)
            };
            self.ui
                .text(label, x + 24.0, r.y + 52.0, 30.0, col, Align::Left, hot);
        }
        self.ui.text(
            tr3(
                "Cima/Baixo escolhe · Enter/A confirma",
                "Up/Down chooses · Enter/A confirms",
                "Arriba/Abajo elige · Enter/A confirma",
            ),
            1240.0,
            702.0,
            14.0,
            alpha(WHITE, 0.6),
            Align::Right,
            false,
        );

        let mut pick = cursor;
        if self.c.pressed(nav::DOWN | nav::RIGHT) {
            pick = (cursor + 1) % options.len();
        }
        if self.c.pressed(nav::UP | nav::LEFT) {
            pick = (cursor + options.len() - 1) % options.len();
        }
        let touched = (0..options.len()).find(|&i| {
            let r = slot(i);
            self.tapped_in(r.x, r.y, r.w, r.h)
        });
        let confirmed = self.c.pressed(nav::OK | nav::START)
            || is_key_pressed(KeyCode::Space)
            || touched.is_some();
        if pick != cursor {
            self.audio.sfx("select");
        }
        let pick = touched.unwrap_or(pick);
        if confirmed {
            self.audio.sfx("confirm");
            let bond = options[pick].0;
            let _ = rivalry::set_bond(&pending.hero, &pending.rival, bond);
            if let Some(run) = self.arcade.as_mut() {
                run.rivalry_after = None;
            }
            self.finish_rival_after(pending.next);
            return;
        }
        self.screen = Screen::Cutscene {
            kind,
            page: pick,
            t,
        };
    }

    fn finish_rival_after(&mut self, next: RivalNext) {
        match next {
            RivalNext::Continue {
                index,
                is_boss,
                boss_count,
            } => {
                self.continue_arcade_fight(index, is_boss, boss_count);
            }
            RivalNext::Ending => {
                let hero_id = self.player_char_id();
                let boss = self.boss_idx();
                let boss_entry_id = boss
                    .map(|b| crate::boss::clean_id(&self.reg.chars[b].id).to_string())
                    .unwrap_or_default();
                self.boss_progression.on_clear(&hero_id, &boss_entry_id);
                self.screen = Screen::Cutscene {
                    kind: 5,
                    page: 0,
                    t: 0.0,
                };
            }
            RivalNext::Results { winner, cur } => {
                self.screen = Screen::Results { winner, cur };
            }
        }
    }
}
