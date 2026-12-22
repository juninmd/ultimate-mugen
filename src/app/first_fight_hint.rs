use super::*;
use crate::i18n::tr3;
use crate::keybinds::label;
use std::cell::Cell;

const SEEN_FILE: &str = "first-fight-hint";
const SHOW_SECONDS: f32 = 8.0;
const FADE_SECONDS: f32 = 0.6;

thread_local! {
    static SHOWN: Cell<f32> = const { Cell::new(0.0) };
    static DONE: Cell<Option<bool>> = const { Cell::new(None) };
}

fn alpha_at(t: f32) -> f32 {
    ((t / FADE_SECONDS).min((SHOW_SECONDS - t) / FADE_SECONDS)).clamp(0.0, 1.0)
}

impl App {
    pub(super) fn first_fight_hint(&mut self, dt: f32) {
        if self.replaying.is_some() || self.c.touch.enabled || self.session.is_none() || self.mode == Mode::Watch {
            return;
        }
        if DONE.with(Cell::get).unwrap_or_else(|| crate::storage::read(SEEN_FILE).is_some()) {
            DONE.with(|d| d.set(Some(true)));
            return;
        }
        let t = SHOWN.with(Cell::get) + dt;
        SHOWN.with(|s| s.set(t));
        if t >= SHOW_SECONDS {
            crate::storage::write(SEEN_FILE, "1");
            DONE.with(|d| d.set(Some(true)));
            return;
        }
        let a = alpha_at(t);
        let k = &self.c.keys.slots[0];
        let moves = if k[..4] == [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
            tr3("Setas", "Arrows", "Flechas").to_string()
        } else {
            format!("{} {} {} {}", label(k[0]), label(k[1]), label(k[2]), label(k[3]))
        };
        let punches = format!("{} {} {}", label(k[4]), label(k[5]), label(k[6]));
        let kicks = format!("{} {} {}", label(k[7]), label(k[8]), label(k[9]));
        let (pt, en, es) = (
            format!("Mover {moves}  ·  Socos {punches}  ·  Chutes {kicks}  ·  Pausa P"),
            format!("Move {moves}  ·  Punches {punches}  ·  Kicks {kicks}  ·  Pause P"),
            format!("Mover {moves}  ·  Puños {punches}  ·  Patadas {kicks}  ·  Pausa P"),
        );
        let line = tr3(&pt, &en, &es);
        let w = self.ui.measure(line, 20.0, false) + 48.0;
        let x = (VW - w) / 2.0;
        let crowded = self.session.as_ref().is_some_and(|s| s.m.team_simul);
        let y = if self.survival.is_some() || crowded { 592.0 } else { VH - 78.0 };
        self.ui.rect(x, y, w, 40.0, Color::new(0.03, 0.02, 0.08, 0.72 * a));
        self.ui.rect(x, y + 38.0, w, 2.0, Color::new(0.96, 0.7, 0.16, a));
        self.ui.text(line, VW / 2.0, y + 27.0, 20.0, Color::new(0.95, 0.94, 1.0, a), Align::Center, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hint_fades_in_holds_and_fades_out() {
        assert_eq!(alpha_at(0.0), 0.0);
        assert_eq!(alpha_at(SHOW_SECONDS / 2.0), 1.0);
        assert_eq!(alpha_at(SHOW_SECONDS), 0.0);
    }
}
