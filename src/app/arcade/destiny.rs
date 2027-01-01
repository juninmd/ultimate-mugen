use crate::app::{alpha, App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::modes::destiny::{self, Path};
use crate::ui::*;

pub(crate) const DESTINY_PICK: u8 = 68;

pub(crate) fn is(kind: u8) -> bool {
    kind == DESTINY_PICK
}

fn slot(index: usize) -> Rect {
    let (w, h) = (560.0, 84.0);
    let x = VW / 2.0 - w / 2.0;
    let y = 430.0 + index as f32 * 104.0;
    Rect::new(x, y, w, h)
}

impl App {
    pub(crate) fn start_arcade_destiny_or(&mut self, fallback_kind: u8) {
        let needs = self
            .arcade
            .as_ref()
            .is_some_and(|r| destiny::Path::from_u8(r.destiny).is_none());
        if needs {
            self.screen = Screen::Cutscene {
                kind: DESTINY_PICK,
                page: 0,
                t: 0.0,
            };
        } else {
            self.screen = Screen::Cutscene {
                kind: fallback_kind,
                page: 0,
                t: 0.0,
            };
        }
    }

    pub(crate) fn destiny_pick_screen(&mut self, cursor: usize, t: f32) {
        let Some(run) = self.arcade.as_ref() else {
            self.screen = Screen::Cutscene {
                kind: 2,
                page: 0,
                t: 0.0,
            };
            return;
        };
        let mut t = t + get_frame_time();
        let cursor = cursor.min(1);
        let hero = self.reg.chars[self.sel.0].name.clone();
        let boss = self.reg.chars[self.sel.1].name.clone();
        let hero_col = rgb(self.reg.chars[self.sel.0].color);
        let boss_col = rgb(self.reg.chars[self.sel.1].color);
        let options = [Path::Guardian, Path::Conqueror];
        let _ = run;

        self.ui
            .rect(0.0, 0.0, VW, VH, Color::new(0.04, 0.03, 0.08, 1.0));
        let glow = Rect::new(0.0, 0.0, VW, VH);
        self.ui.rect(
            glow.x,
            glow.y,
            glow.w,
            glow.h,
            Color::new(0.10, 0.06, 0.16, 0.35),
        );
        self.ui.text(
            crate::i18n::tr3("DESTINO", "DESTINY", "DESTINO"),
            VW / 2.0,
            90.0,
            42.0,
            hero_col,
            Align::Center,
            true,
        );
        self.ui.text(
            &destiny::boss_last_words(&boss),
            VW / 2.0,
            170.0,
            24.0,
            boss_col,
            Align::Center,
            false,
        );
        self.ui.text(
            destiny::prompt(),
            VW / 2.0,
            240.0,
            30.0,
            WHITE,
            Align::Center,
            true,
        );
        self.ui.text(
            &format!("{}  vs  {}", hero, boss),
            VW / 2.0,
            290.0,
            18.0,
            alpha(WHITE, 0.65),
            Align::Center,
            false,
        );

        for (i, path) in options.iter().enumerate() {
            let r = slot(i);
            let hot = i == cursor;
            let reach = if hot { 16.0 } else { 0.0 };
            let x = r.x - reach;
            let w = r.w + reach;
            let bg = if hot {
                Color::new(0.20, 0.14, 0.28, 0.96)
            } else {
                Color::new(0.08, 0.06, 0.14, 0.92)
            };
            self.ui.rect(x, r.y, w, r.h, bg);
            self.ui.rect_lines(
                x,
                r.y,
                w,
                r.h,
                if hot { 3.0 } else { 2.0 },
                if hot { hero_col } else { alpha(hero_col, 0.45) },
            );
            let col = if hot {
                WHITE
            } else {
                Color::new(0.86, 0.82, 0.78, 1.0)
            };
            self.ui.text(
                path.label(),
                x + 24.0,
                r.y + 38.0,
                30.0,
                col,
                Align::Left,
                hot,
            );
            self.ui.text(
                path.hint(),
                x + 24.0,
                r.y + 66.0,
                16.0,
                alpha(WHITE, 0.72),
                Align::Left,
                false,
            );
        }
        self.ui.text(
            crate::i18n::tr3(
                "Cima/Baixo escolhe · Enter/A confirma",
                "Up/Down chooses · Enter/A confirms",
                "Arriba/Abajo elige · Enter/A confirma",
            ),
            VW / 2.0,
            690.0,
            14.0,
            alpha(WHITE, 0.6),
            Align::Center,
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
        let confirmed = self.c.pressed(nav::OK | nav::START) || touched.is_some();
        if pick != cursor {
            self.audio.sfx("select");
        }
        let pick = touched.unwrap_or(pick);
        if confirmed {
            self.audio.sfx("confirm");
            if let Some(run) = self.arcade.as_mut() {
                run.destiny = options[pick].key();
            }
            self.screen = Screen::Cutscene {
                kind: 2,
                page: 0,
                t: 0.0,
            };
            return;
        }
        self.screen = Screen::Cutscene {
            kind: DESTINY_PICK,
            page: pick,
            t,
        };
    }

    pub(crate) fn destiny_ending_script(
        &self,
        rival_beaten: bool,
        no_continues: bool,
    ) -> Option<Vec<crate::app::cutscene::Page>> {
        let run = self.arcade.as_ref()?;
        let path = destiny::Path::from_u8(run.destiny)?;
        let hero = self.reg.chars[self.sel.0].name.clone();
        let hero_id = self.player_char_id();
        let boss = self.reg.chars[self.sel.1].name.clone();
        let lines = destiny::ending_lines(&hero_id, path);
        let mut pages = vec![
            crate::app::cutscene::pg(2, destiny::boss_last_words(&boss)),
            crate::app::cutscene::pg(1, destiny::hero_answer(&hero, path)),
            crate::app::cutscene::pg(0, lines[0].to_string()),
            crate::app::cutscene::pg(0, lines[1].to_string()),
            crate::app::cutscene::pg(0, lines[2].to_string()),
        ];
        if rival_beaten {
            if let Some(line) = crate::modes::rivalry::ending_line(&hero_id, &hero) {
                pages.push(crate::app::cutscene::pg(0, line));
            }
        }
        if no_continues {
            pages.push(crate::app::cutscene::pg(1, crate::i18n::tr3("Sem quedas. Sem recuos. Esta vitória foi perfeita do primeiro ao último golpe.", "No falls. No retreats. This victory was flawless from the first blow to the last.", "Sin caídas. Sin retrocesos. Esta victoria fue impecable desde el primer golpe hasta el último.")));
        }
        pages.push(crate::app::cutscene::pg(
            0,
            destiny::final_line(&hero, path),
        ));
        Some(pages)
    }
}
