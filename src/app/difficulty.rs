use super::*;
use crate::i18n::tr3;
use std::cell::Cell;

const FLAG: &str = "loss-streak";
pub(super) const LOSSES_TO_OFFER: u32 = 3;
const STRIP: (f32, f32, f32, f32) = (480.0, 478.0, 630.0, 44.0);

const LABELS: [[&str; 3]; 8] = [
    ["Fácil", "Easy", "Fácil"],
    ["Tranquilo", "Relaxed", "Tranquilo"],
    ["Casual", "Casual", "Casual"],
    ["Normal", "Normal", "Normal"],
    ["Desafiante", "Challenging", "Desafiante"],
    ["Difícil", "Hard", "Difícil"],
    ["Mestre", "Master", "Maestro"],
    ["Lendário", "Legendary", "Legendario"],
];

pub(super) fn label(level: i32) -> &'static str {
    let row = LABELS[(level.clamp(1, 8) - 1) as usize];
    tr3(row[0], row[1], row[2])
}

pub(super) fn next_streak(streak: u32, won: bool) -> u32 {
    if won {
        0
    } else {
        streak.saturating_add(1)
    }
}

pub(super) fn offered_level(streak: u32, level: i32) -> Option<i32> {
    (streak >= LOSSES_TO_OFFER && level > 1).then(|| (level - 1).clamp(1, 8))
}

pub(super) fn parse_streak(text: Option<&str>) -> u32 {
    text.and_then(|t| t.trim().parse().ok()).unwrap_or(0)
}

thread_local! {
    static STREAK: Cell<Option<u32>> = const { Cell::new(None) };
}

fn streak() -> u32 {
    STREAK.with(Cell::get).unwrap_or_else(|| {
        let value = parse_streak(crate::storage::read(FLAG).as_deref());
        STREAK.with(|s| s.set(Some(value)));
        value
    })
}

fn save_streak(value: u32) {
    crate::storage::write(FLAG, &value.to_string());
    STREAK.with(|s| s.set(Some(value)));
}

impl App {
    pub(super) fn difficulty_track(&mut self, won: bool) {
        if matches!(self.mode, Mode::Versus | Mode::Watch | Mode::Training) {
            return;
        }
        save_streak(next_streak(streak(), won));
    }

    pub(super) fn difficulty_offer_pending(&self) -> bool {
        offered_level(streak(), self.ai_level).is_some()
    }

    pub(super) fn difficulty_offer(&mut self) -> bool {
        let Some(lower) = offered_level(streak(), self.ai_level) else {
            return false;
        };
        let (x, y, w, h) = STRIP;
        self.ui.adapted_glass(x, y, w, h, hex("#ffcc33"), 0.96);
        let losses = streak();
        let name = label(lower);
        let line = tr3(
            &format!("{losses} derrotas seguidas. Baixar a dificuldade para {name}?"),
            &format!("{losses} losses in a row. Lower the difficulty to {name}?"),
            &format!("{losses} derrotas seguidas. ¿Bajar la dificultad a {name}?"),
        )
        .to_string();
        let shown = self.fit_line(&line, 18.0, w - 190.0);
        self.ui
            .text(&shown, x + 16.0, y + 28.0, 18.0, WHITE, Align::Left, false);
        let yes = (x + w - 176.0, y + 7.0, 80.0, 30.0);
        let no = (x + w - 88.0, y + 7.0, 72.0, 30.0);
        for (rect, text, hot) in [
            (yes, tr3("1 · Sim", "1 · Yes", "1 · Sí"), true),
            (no, tr3("2 · Não", "2 · No", "2 · No"), false),
        ] {
            self.ui.rect(
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                if hot { hex("#ffcc33") } else { hex("#3b3552") },
            );
            let ink = if hot { hex("#12051f") } else { WHITE };
            self.ui.text(
                text,
                rect.0 + rect.2 / 2.0,
                rect.1 + 21.0,
                17.0,
                ink,
                Align::Center,
                true,
            );
        }
        if is_key_pressed(KeyCode::Key1) || self.tapped_in(yes.0, yes.1, yes.2, yes.3) {
            self.ai_level = lower;
            save_streak(0);
            self.audio.sfx("confirm");
        } else if is_key_pressed(KeyCode::Key2) || self.tapped_in(no.0, no.1, no.2, no.3) {
            save_streak(0);
            self.audio.sfx("back");
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{label, next_streak, offered_level, parse_streak};

    #[test]
    fn every_level_has_a_friendly_label() {
        let names: Vec<&str> = (1..=8).map(label).collect();
        assert!(names.iter().all(|n| !n.is_empty()));
        assert_eq!(label(0), label(1));
        assert_eq!(label(99), label(8));
    }

    #[test]
    fn three_losses_offer_one_level_down_and_a_win_resets() {
        let mut streak = 0;
        for _ in 0..3 {
            streak = next_streak(streak, false);
        }
        assert_eq!(offered_level(streak, 4), Some(3));
        assert_eq!(offered_level(streak, 1), None);
        assert_eq!(offered_level(2, 4), None);
        assert_eq!(next_streak(streak, true), 0);
    }

    #[test]
    fn stored_streak_parses_defensively() {
        assert_eq!(parse_streak(Some("3")), 3);
        assert_eq!(parse_streak(Some("junk")), 0);
        assert_eq!(parse_streak(None), 0);
    }
}
