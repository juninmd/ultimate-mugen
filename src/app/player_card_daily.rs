use super::*;
use crate::i18n::tr3;
use crate::player_card::{mastery, Challenge, Goal};

const TOP: f32 = 212.0;
const ROW_H: f32 = 112.0;
const ROW_GAP: f32 = 10.0;
const DONE: &str = "#2ecc71";

fn reward_line(c: &Challenge) -> String {
    let xp = c.reward;
    tr3(
        &format!("+{xp} XP para o lutador da partida"),
        &format!("+{xp} XP for the fighter you used"),
        &format!("+{xp} XP para el luchador usado"),
    )
    .to_string()
}

impl App {
    pub(super) fn daily_tab(&mut self) {
        let list = self.daily_challenges();
        let (progress, done) = self.daily_progress();
        let finished = done.iter().filter(|&&d| d).count();
        let head = tr3(
            &format!(
                "Desafios de hoje · {finished}/{} feitos · novos em {}",
                list.len(),
                crate::tower::daily::countdown_label()
            ),
            &format!(
                "Today's challenges · {finished}/{} done · new ones in {}",
                list.len(),
                crate::tower::daily::countdown_label()
            ),
            &format!(
                "Desafíos de hoy · {finished}/{} hechos · nuevos en {}",
                list.len(),
                crate::tower::daily::countdown_label()
            ),
        )
        .to_string();
        self.ui
            .text(&head, 40.0, TOP, 22.0, hex("#ffcc33"), Align::Left, true);
        for (k, c) in list.iter().enumerate() {
            let y = TOP + 22.0 + k as f32 * (ROW_H + ROW_GAP);
            self.daily_row(c, y, progress[k], done[k]);
        }
        let note = tr3(
            "Cada partida também treina o lutador usado: vitória +12 XP, derrota +4 XP. O nível aparece na aba Lutadores.",
            "Every match also trains the fighter you used: win +12 XP, loss +4 XP. Levels show on the Fighters tab.",
            "Cada partida también entrena al luchador usado: victoria +12 XP, derrota +4 XP. El nivel aparece en la pestaña Luchadores.",
        );
        let shown = self.fit_line(note, 18.0, 1200.0);
        self.ui.text(
            &shown,
            40.0,
            TOP + 22.0 + 3.0 * (ROW_H + ROW_GAP) + 24.0,
            18.0,
            hex("#a49cc0"),
            Align::Left,
            false,
        );
    }

    fn daily_row(&mut self, c: &Challenge, y: f32, progress: u32, done: bool) {
        let tint = if done { hex(DONE) } else { hex("#7d5bff") };
        self.ui.adapted_glass(40.0, y, 1200.0, ROW_H, tint, 1.0);
        let fighter = c.fighter.as_deref().and_then(|id| self.fighter_index(id));
        let name = c
            .fighter
            .as_deref()
            .map(|id| self.fighter_name(id))
            .unwrap_or_default();
        let mut text_x = 64.0;
        if let (Goal::WinWith, Some(index)) = (c.goal, fighter) {
            self.face_tile(index, 60.0, y + 14.0, ROW_H - 28.0, 1.0);
            text_x = 60.0 + ROW_H - 28.0 + 20.0;
        }
        self.ui.text(
            &c.label(&name),
            text_x,
            y + 46.0,
            26.0,
            if done { hex(DONE) } else { WHITE },
            Align::Left,
            true,
        );
        self.ui.text(
            &reward_line(c),
            text_x,
            y + 80.0,
            18.0,
            hex("#7dffb0"),
            Align::Left,
            false,
        );
        self.ui.adapted_meter(
            780.0,
            y + 48.0,
            300.0,
            progress as f32 / c.need.max(1) as f32,
        );
        let right = if done {
            tr3("FEITO", "DONE", "HECHO").to_string()
        } else {
            format!("{progress} / {}", c.need)
        };
        self.ui.text(
            &right,
            1216.0,
            y + 62.0,
            24.0,
            if done { hex(DONE) } else { WHITE },
            Align::Right,
            true,
        );
    }
}
