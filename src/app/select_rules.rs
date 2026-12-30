use super::*;
use crate::i18n::tr3;
use crate::settings::{Settings, GAME_SPEEDS, LIFE_PERCENT, ROUNDS_TO_WIN, ROUND_SECONDS};
use std::cell::Cell;

mod draw;
#[cfg(test)]
mod tests;

pub(super) const CHIP: (f32, f32, f32) = (510.0, 208.0, 190.0);
pub(super) const PANEL: (f32, f32, f32, f32) = (320.0, 60.0, 640.0, 580.0);
pub(super) const ROWS: usize = 6;
pub(super) const ROW_X: f32 = 360.0;
pub(super) const ROW_W: f32 = 560.0;
pub(super) const ROW_Y: f32 = 160.0;
pub(super) const ROW_H: f32 = 52.0;
pub(super) const PITCH: f32 = 60.0;
pub(super) const CLOSE: (f32, f32, f32, f32) = (886.0, 78.0, 44.0, 30.0);

#[derive(Clone, Copy)]
pub(super) struct Sheet {
    pub(super) row: usize,
}

thread_local! {
    static SHEET: Cell<Option<Sheet>> = const { Cell::new(None) };
}

pub(super) fn row_rect(index: usize) -> (f32, f32, f32, f32) {
    (ROW_X, ROW_Y + index as f32 * PITCH, ROW_W, ROW_H)
}

fn wrap(value: usize, dir: i32, len: usize) -> usize {
    (value as i32 + dir).rem_euclid(len as i32) as usize
}

pub(crate) fn cycle_rules(settings: &mut Settings, row: usize, dir: i32) -> bool {
    if dir == 0 {
        return false;
    }
    match row {
        0 => settings.round_time = wrap(settings.round_time, dir, ROUND_SECONDS.len()),
        1 => settings.rounds = wrap(settings.rounds, dir, ROUNDS_TO_WIN.len()),
        2 => settings.life = wrap(settings.life, dir, LIFE_PERCENT.len()),
        3 => settings.game_speed = wrap(settings.game_speed, dir, GAME_SPEEDS.len()),
        4 => settings.single_round = !settings.single_round,
        5 => {
            settings.knockdown = wrap(
                settings.knockdown,
                dir,
                ume_engine::matchs::KNOCKDOWN_PRESETS.len(),
            )
        }
        _ => return false,
    }
    true
}

pub(super) fn summary(settings: &Settings) -> String {
    let seconds = ROUND_SECONDS[settings.round_time.min(ROUND_SECONDS.len() - 1)];
    let time = if seconds == 0 {
        "∞".to_string()
    } else {
        format!("{seconds}s")
    };
    let rounds = ROUNDS_TO_WIN[settings.rounds.min(ROUNDS_TO_WIN.len() - 1)];
    let life = LIFE_PERCENT[settings.life.min(LIFE_PERCENT.len() - 1)];
    format!("{time}·{rounds}R·{life}%")
}

pub(super) fn overridden() -> bool {
    crate::tweaks::current().rules != crate::tweaks::RuleOverrides::default()
}

pub(super) fn row_label(row: usize) -> &'static str {
    match row {
        0 => tr3("Tempo do round", "Round time", "Tiempo de ronda"),
        1 => tr3("Rounds para vencer", "Rounds to win", "Rondas para ganar"),
        2 => tr3(
            "Vida dos lutadores",
            "Fighter life",
            "Vida de los luchadores",
        ),
        3 => tr3("Velocidade do jogo", "Game speed", "Velocidad del juego"),
        4 => tr3("Round único", "Single round", "Ronda única"),
        _ => tr3(
            "Quedas ao apanhar",
            "Knockdowns on hit",
            "Caídas al recibir golpes",
        ),
    }
}

pub(super) fn row_value(settings: &Settings, row: usize) -> String {
    match row {
        0 => match ROUND_SECONDS[settings.round_time.min(ROUND_SECONDS.len() - 1)] {
            0 => tr3("Infinito", "Infinite", "Infinito").to_string(),
            n => format!("{n} s"),
        },
        1 => format!(
            "{} {}",
            tr3("Melhor de", "Best of", "Al mejor de"),
            ROUNDS_TO_WIN[settings.rounds.min(ROUNDS_TO_WIN.len() - 1)] * 2 - 1
        ),
        2 => format!(
            "{}%",
            LIFE_PERCENT[settings.life.min(LIFE_PERCENT.len() - 1)]
        ),
        3 => format!(
            "{:.0}%",
            GAME_SPEEDS[settings.game_speed.min(GAME_SPEEDS.len() - 1)] * 100.0
        ),
        4 => if settings.single_round {
            tr3("LIGADO", "ON", "SÍ")
        } else {
            tr3("DESLIGADO", "OFF", "NO")
        }
        .to_string(),
        _ => super::settings_screen::knockdown_label(settings.knockdown),
    }
}

impl App {
    pub(super) fn rules_chip(&mut self) {
        let Screen::Select { .. } = self.screen else {
            return;
        };
        let mut label = format!(
            "{}{} {}",
            self.key_tag("T"),
            tr3("REGRAS", "RULES", "REGLAS"),
            summary(&self.settings)
        );
        if overridden() {
            label.push('*');
        }
        let clicked = self.select_chip_w(CHIP.0, CHIP.1, CHIP.2, &label, false);
        if !clicked && !is_key_pressed(KeyCode::T) {
            return;
        }
        self.open_rules();
        self.audio.sfx("select");
    }

    pub(crate) fn open_rules(&mut self) {
        SHEET.with(|slot| slot.set(Some(Sheet { row: 0 })));
    }

    pub(crate) fn close_rules(&mut self) {
        SHEET.with(|slot| slot.set(None));
    }

    pub(super) fn rules_page(&mut self) -> bool {
        let Some(mut sheet) = SHEET.with(Cell::get) else {
            return false;
        };
        let leave = is_key_pressed(KeyCode::T)
            || is_key_pressed(KeyCode::Escape)
            || self.c.pressed(nav::BACK);
        let ok = self.c.pressed(nav::OK | nav::START);
        let close = self.clicked_rect(CLOSE.0, CLOSE.1, CLOSE.2, CLOSE.3);
        if leave || ok || close {
            self.close_rules();
            self.audio.sfx(if ok { "confirm" } else { "select" });
            return true;
        }
        let mut moved = i32::from(self.c.pressed(nav::DOWN)) - i32::from(self.c.pressed(nav::UP));
        let wheel = mouse_wheel().1;
        if wheel > 0.0 {
            moved -= 1;
        } else if wheel < 0.0 {
            moved += 1;
        }
        if moved != 0 {
            sheet.row = (sheet.row as i32 + moved).rem_euclid(ROWS as i32) as usize;
            self.audio.sfx("select");
        }
        let mut dir = i32::from(self.c.pressed(nav::RIGHT)) - i32::from(self.c.pressed(nav::LEFT));
        let pointer = self.ui.to_virtual(mouse_position().into());
        for index in 0..ROWS {
            let (x, y, w, h) = row_rect(index);
            if self.clicked_rect(x, y, w, h) {
                sheet.row = index;
                let zone = x + w - 360.0;
                if pointer.x > zone {
                    dir = if pointer.x < x + w - 180.0 { -1 } else { 1 };
                }
            }
        }
        if dir != 0 && cycle_rules(&mut self.settings, sheet.row, dir) {
            self.settings.save();
            self.audio.sfx("select");
        }
        let backdrop = match self.screen {
            Screen::Select { cur, picking, .. } => cur[picking.min(1)],
            _ => 0,
        };
        self.select_backdrop(backdrop);
        draw::draw(self, sheet);
        SHEET.with(|slot| slot.set(Some(sheet)));
        true
    }
}
