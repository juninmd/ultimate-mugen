use super::*;
use crate::comic::{panel::Panel, CREAM, INK};
use crate::i18n::tr3;
use crate::keybinds::label;
use std::cell::Cell;

const SEEN_FILES: [&str; 4] = [
    "first-fight-hint",
    "arena-guard-hint",
    "arena-3d-hint",
    "street-walk-hint",
];
const ARENA: usize = 1;
const RING: usize = 2;
const STREET: usize = 3;
const SHOW_SECONDS: f32 = 8.0;
const FADE_SECONDS: f32 = 0.6;

thread_local! {
    static SHOWN: Cell<[f32; 4]> = const { Cell::new([0.0; 4]) };
    static DONE: Cell<[Option<bool>; 4]> = const { Cell::new([None; 4]) };
}

fn alpha_at(t: f32) -> f32 {
    ((t / FADE_SECONDS).min((SHOW_SECONDS - t) / FADE_SECONDS)).clamp(0.0, 1.0)
}

fn advance(hint: usize, dt: f32) -> Option<f32> {
    let mut done = DONE.with(Cell::get);
    let seen = *done[hint].get_or_insert_with(|| crate::storage::read(SEEN_FILES[hint]).is_some());
    let mut shown = SHOWN.with(Cell::get);
    shown[hint] += dt;
    SHOWN.with(|s| s.set(shown));
    if !seen && shown[hint] >= SHOW_SECONDS {
        crate::storage::write(SEEN_FILES[hint], "1");
        done[hint] = Some(true);
    }
    DONE.with(|d| d.set(done));
    (!seen && shown[hint] < SHOW_SECONDS).then_some(shown[hint])
}

impl App {
    pub(super) fn first_fight_hint(&mut self, dt: f32) -> bool {
        let hint = match self.mode {
            Mode::PowerArena => ARENA,
            Mode::Arena3d => RING,
            Mode::Story => STREET,
            _ => 0,
        };
        if self.replaying.is_some()
            || self.session.is_none()
            || self.mode == Mode::Watch
            || (self.c.touch.enabled && hint == 0)
        {
            return false;
        }
        let Some(t) = advance(hint, dt) else {
            return false;
        };
        if hint != 0 {
            let line = match hint {
                RING => self.arena3d_hint(),
                STREET => self.street_hint(),
                _ => self.arena_guard_line(),
            };
            self.hint_card(&line, alpha_at(t));
            return true;
        }
        let a = alpha_at(t);
        let k = &self.c.keys.slots[0];
        let moves = if k[..4] == [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
            tr3("Setas", "Arrows", "Flechas").to_string()
        } else {
            format!(
                "{} {} {} {}",
                label(k[0]),
                label(k[1]),
                label(k[2]),
                label(k[3])
            )
        };
        let punches = format!("{} {} {}", label(k[4]), label(k[5]), label(k[6]));
        let kicks = format!("{} {} {}", label(k[7]), label(k[8]), label(k[9]));
        let (pt, en, es) = (
            format!("Mover {moves}  ·  Socos {punches}  ·  Chutes {kicks}  ·  P pausa, aba GOLPES = lista de golpes"),
            format!("Move {moves}  ·  Punches {punches}  ·  Kicks {kicks}  ·  P pauses, MOVES tab = move list"),
            format!("Mover {moves}  ·  Puños {punches}  ·  Patadas {kicks}  ·  P pausa, pestaña GOLPES = lista de golpes"),
        );
        self.hint_card(tr3(&pt, &en, &es), a);
        true
    }

    pub(super) fn hint_card(&self, line: &str, a: f32) {
        let w = self.ui.measure(line, 20.0, false) + 48.0;
        let x = (VW - w) / 2.0;
        let crowded = self.session.as_ref().is_some_and(|s| s.m.team_simul);
        let y = if self.survival.is_some() || crowded {
            592.0
        } else {
            VH - 78.0
        };
        if self.mode.told_as_a_comic() {
            Panel::strip(&self.ui, (VW / 2.0, y), (w / 2.0, 38.0), alpha(CREAM, a));
            self.ui.text(
                line,
                VW / 2.0,
                y + 26.0,
                20.0,
                alpha(INK, a),
                Align::Center,
                false,
            );
            return;
        }
        self.ui
            .hud_card((x, y, w, 40.0), Color::new(0.96, 0.7, 0.16, 1.0), a);
        self.ui.text(
            line,
            VW / 2.0,
            y + 27.0,
            20.0,
            Color::new(0.95, 0.94, 1.0, a),
            Align::Center,
            false,
        );
    }
}
