use super::*;
use crate::i18n::tr3;
use crate::player_card::mastery;

const DONE: &str = "#2ecc71";

impl App {
    pub(super) fn draw_bout_reward(&mut self) {
        let Some(reward) = self.last_reward.clone() else {
            return;
        };
        let (x, y, w, h) = (
            480.0,
            520.0,
            630.0,
            92.0 + (reward.finished.len()
                + usize::from(reward.boss_record.is_some())
                + usize::from(reward.streak_bonus > 0)) as f32
                * 30.0,
        );
        let index = self.fighter_index(&reward.fighter);
        let color = index
            .map(|i| rgb(self.reg.chars[i].color))
            .unwrap_or(hex("#7d5bff"));
        self.ui.adapted_glass(x, y, w, h, color, 1.0);
        let (before, after) = (mastery(reward.xp_before), mastery(reward.xp_after));
        let lv = tr3("NV", "LV", "NV");
        let rank = crate::player_card::title(after.level);
        let title = format!(
            "{} · {lv} {} · {}",
            self.fighter_name(&reward.fighter).to_uppercase(),
            after.level,
            rank.to_uppercase()
        );
        self.ui
            .text(&title, x + 20.0, y + 32.0, 22.0, WHITE, Align::Left, true);
        let gained = format!("+{} XP", reward.xp_after - reward.xp_before);
        self.ui.text(
            &gained,
            x + w - 20.0,
            y + 32.0,
            22.0,
            hex("#7dffb0"),
            Align::Right,
            true,
        );
        self.ui
            .adapted_meter(x + 20.0, y + 46.0, w - 40.0, after.progress);
        if after.level > before.level {
            let up = tr3(
                &format!("SUBIU PARA O NÍVEL {}!", after.level),
                &format!("LEVEL UP! NOW LEVEL {}", after.level),
                &format!("¡SUBIÓ AL NIVEL {}!", after.level),
            )
            .to_string();
            self.ui.text(
                &up,
                x + w / 2.0,
                y + 80.0,
                18.0,
                hex("#ffcc33"),
                Align::Center,
                true,
            );
        } else if let Some(left) = after.to_next {
            let next = tr3(
                &format!("faltam {left} XP para o nível {}", after.level + 1),
                &format!("{left} XP to level {}", after.level + 1),
                &format!("faltan {left} XP para el nivel {}", after.level + 1),
            )
            .to_string();
            self.ui.text(
                &next,
                x + w / 2.0,
                y + 80.0,
                16.0,
                hex("#a49cc0"),
                Align::Center,
                false,
            );
        }
        for (k, c) in reward.finished.iter().enumerate() {
            let name = c
                .fighter
                .as_deref()
                .map(|id| self.fighter_name(id))
                .unwrap_or_default();
            let line = format!(
                "{} · {}  +{} XP",
                tr3("DESAFIO FEITO", "CHALLENGE DONE", "DESAFÍO HECHO"),
                c.label(&name),
                c.reward
            );
            let shown = self.fit_line(&line, 17.0, w - 40.0);
            self.ui.text(
                &shown,
                x + 20.0,
                y + 112.0 + k as f32 * 30.0,
                17.0,
                hex(DONE),
                Align::Left,
                true,
            );
        }
        if let Some(best) = &reward.boss_record {
            let row = y + 112.0 + reward.finished.len() as f32 * 30.0;
            self.ui.text(
                &boss_record_line(best),
                x + 20.0,
                row,
                17.0,
                hex("#ffcc33"),
                Align::Left,
                true,
            );
        }
        if reward.streak_bonus > 0 {
            let row = y
                + 112.0
                + (reward.finished.len() + usize::from(reward.boss_record.is_some())) as f32 * 30.0;
            self.ui.text(
                &streak_line(reward.streak, reward.streak_bonus),
                x + 20.0,
                row,
                17.0,
                hex("#ff9f1a"),
                Align::Left,
                true,
            );
        }
    }
}

fn boss_record_line(best: &crate::player_card::BossBest) -> String {
    let (squad, time) = (best.squad, crate::player_card::clock(best.seconds));
    tr3(
        &format!("NOVO RECORDE DO CHEFE DO DIA · equipe de {squad} em {time}"),
        &format!("NEW DAILY BOSS RECORD · squad of {squad} in {time}"),
        &format!("NUEVO RÉCORD DEL JEFE DEL DÍA · equipo de {squad} en {time}"),
    )
    .to_string()
}

fn streak_line(streak: u32, xp: u32) -> String {
    tr3(
        &format!("SEQUÊNCIA DE {streak} VITÓRIAS  +{xp} XP"),
        &format!("{streak}-WIN STREAK  +{xp} XP"),
        &format!("RACHA DE {streak} VICTORIAS  +{xp} XP"),
    )
    .to_string()
}
