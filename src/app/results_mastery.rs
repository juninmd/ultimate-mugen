use super::*;
use crate::i18n::tr3;
use crate::player_card::{mastery, title, title_rank};

const CARD: (f32, f32, f32, f32) = (52.0, 392.0, 340.0, 108.0);

fn new_title(before_level: u32, after_level: u32) -> Option<&'static str> {
    let (before, after) = (title_rank(before_level), title_rank(after_level));
    (after > before).then(|| title(after_level))
}

impl App {
    pub(super) fn results_mastery_draw(&self, winner: usize) {
        if self.replaying.is_some() || self.mode == Mode::Training {
            return;
        }
        let idx = if winner == 0 { self.sel.0 } else { self.sel.1 };
        let Some(entry) = self.reg.chars.get(idx) else {
            return;
        };
        let fighter = entry.id.clone();
        let name = entry.name.to_uppercase();
        let xp = self.player.fighter_xp_of(&fighter);
        let m = mastery(xp);
        let rank = title(m.level);
        let accent = rgb(entry.color);
        let (x, y, w, h) = CARD;
        self.ui.adapted_glass(x, y, w, h, accent, 0.96);
        let head = tr3(
            "MAESTRIA DO LUTADOR",
            "FIGHTER MASTERY",
            "MAESTRÍA DEL LUCHADOR",
        );
        self.ui.text(
            head,
            x + 16.0,
            y + 20.0,
            13.0,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        let shown = self.fit_line(&name, 20.0, w - 32.0);
        self.ui
            .text(&shown, x + 16.0, y + 42.0, 20.0, WHITE, Align::Left, true);
        self.ui.text(
            rank,
            x + 16.0,
            y + 66.0,
            24.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        let lv = tr3("NV", "LV", "NV");
        let lv_text = format!("{lv} {}", m.level);
        self.ui.text(
            &lv_text,
            x + w - 16.0,
            y + 66.0,
            18.0,
            hex("#7dffb0"),
            Align::Right,
            true,
        );
        self.ui.rect(
            x + 16.0,
            y + 80.0,
            w - 32.0,
            8.0,
            Color::new(1.0, 1.0, 1.0, 0.12),
        );
        self.ui.rect(
            x + 16.0,
            y + 80.0,
            (w - 32.0) * m.progress,
            8.0,
            hex("#7dffb0"),
        );
        if let Some(next) = m.to_next {
            let next_title = if title_rank(m.level + 1) != title_rank(m.level) {
                Some(title(m.level + 1))
            } else {
                None
            };
            let tail = match next_title {
                Some(nt) => tr3(
                    &format!("{next} XP · próximo título: {nt}"),
                    &format!("{next} XP · next title: {nt}"),
                    &format!("{next} XP · próximo título: {nt}"),
                )
                .to_string(),
                None => tr3(
                    &format!("{next} XP para o próximo nível"),
                    &format!("{next} XP to next level"),
                    &format!("{next} XP para el siguiente nivel"),
                )
                .to_string(),
            };
            let tail = self.fit_line(&tail, 12.0, w - 32.0);
            self.ui.text(
                &tail,
                x + 16.0,
                y + 100.0,
                12.0,
                hex("#a49cc0"),
                Align::Left,
                false,
            );
        } else {
            let max = tr3(
                "NÍVEL MÁXIMO · TÍTULO LENDÁRIO",
                "MAX LEVEL · LEGENDARY TITLE",
                "NIVEL MÁXIMO · TÍTULO LEGENDARIO",
            );
            self.ui.text(
                max,
                x + 16.0,
                y + 100.0,
                12.0,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
        }
        let reward = self.last_reward.as_ref().filter(|r| r.fighter == fighter);
        if let Some(unlocked) =
            reward.and_then(|r| new_title(mastery(r.xp_before).level, mastery(r.xp_after).level))
        {
            let msg = tr3(
                "NOVO TÍTULO DESBLOQUEADO",
                "NEW TITLE UNLOCKED",
                "NUEVO TÍTULO DESBLOQUEADO",
            );
            self.ui.text(
                msg,
                x + 16.0,
                y - 10.0,
                14.0,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
            self.ui.text(
                unlocked,
                x + w - 16.0,
                y - 10.0,
                14.0,
                WHITE,
                Align::Right,
                true,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::new_title;

    #[test]
    fn new_title_only_appears_when_rank_changes() {
        assert!(new_title(1, 1).is_none());
        assert!(new_title(3, 3).is_none());
        assert!(new_title(3, 4).is_some());
        assert!(new_title(9, 10).is_some());
        assert!(new_title(4, 6).is_none());
        assert!(new_title(29, 30).is_some());
    }
}
