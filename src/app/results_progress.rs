use super::*;
use crate::i18n::tr3;
use crate::player_card::Goal;

const STRIP: (f32, f32, f32, f32) = (480.0, 478.0, 630.0, 44.0);

pub(super) fn nearest(rows: &[(u32, u32, bool)]) -> Option<usize> {
    rows.iter()
        .enumerate()
        .filter(|(_, &(_, need, done))| !done && need > 0)
        .max_by(|(_, a), (_, b)| {
            let ratio = |r: &(u32, u32, bool)| r.0.min(r.1) as f32 / r.1 as f32;
            ratio(a)
                .partial_cmp(&ratio(b))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| (b.1 - b.0.min(b.1)).cmp(&(a.1 - a.0.min(a.1))))
        })
        .map(|(i, _)| i)
}

fn ratio(progress: u32, need: u32) -> f32 {
    if need == 0 {
        0.0
    } else {
        progress.min(need) as f32 / need as f32
    }
}

impl App {
    fn daily_line(&self) -> Option<(f32, String, Goal, Option<String>)> {
        let list = self.daily_challenges();
        let (progress, done) = self.daily_progress();
        let rows: Vec<(u32, u32, bool)> = list
            .iter()
            .enumerate()
            .map(|(i, c)| (progress[i], c.need, done[i]))
            .collect();
        let at = nearest(&rows)?;
        let challenge = &list[at];
        let name = challenge
            .fighter
            .as_deref()
            .map(|id| self.fighter_name(id))
            .unwrap_or_default();
        let (have, need) = (progress[at], challenge.need);
        let label = challenge.label(&name);
        let line = tr3(
            &format!("Desafio de hoje: {label} · {have}/{need}"),
            &format!("Today's challenge: {label} · {have}/{need}"),
            &format!("Desafío de hoy: {label} · {have}/{need}"),
        )
        .to_string();
        Some((
            ratio(have, need),
            line,
            challenge.goal,
            challenge.fighter.clone(),
        ))
    }

    fn achievement_line(&self) -> Option<(f32, String)> {
        let all = crate::player_card::achievements(&self.player);
        let rows: Vec<(u32, u32, bool)> = all
            .iter()
            .map(|a| {
                (
                    a.value,
                    a.next_tier().unwrap_or(a.value),
                    a.next_tier().is_none(),
                )
            })
            .collect();
        let at = nearest(&rows)?;
        let found = &all[at];
        let need = found.next_tier()?;
        let (title, goal, have) = (found.title, found.goal, found.value);
        let line = tr3(
            &format!("Conquista próxima: {title} · {goal} {have}/{need}"),
            &format!("Next achievement: {title} · {goal} {have}/{need}"),
            &format!("Logro cercano: {title} · {goal} {have}/{need}"),
        )
        .to_string();
        Some((ratio(have, need), line))
    }

    fn next_action(&self, winner: usize, goal: Option<(Goal, Option<String>)>) -> String {
        let line = match goal {
            Some((Goal::WinWith, Some(fighter)))
                if self.fighter_index(&fighter) != Some(self.sel.0) =>
            {
                let name = self.fighter_name(&fighter);
                return tr3(
                    &format!("Próxima ação: troque para {name} em Personagens"),
                    &format!("Next step: switch to {name} in Characters"),
                    &format!("Siguiente paso: cambia a {name} en Personajes"),
                )
                .to_string();
            }
            Some((Goal::ArenaKos, _)) => tr3(
                "Próxima ação: Arena do Poder no menu",
                "Next step: Power Arena in the menu",
                "Siguiente paso: Arena del Poder en el menú",
            ),
            Some((Goal::BossWin, _)) => tr3(
                "Próxima ação: Modo Boss no menu",
                "Next step: Boss Mode in the menu",
                "Siguiente paso: Modo Jefe en el menú",
            ),
            _ if winner == 0 => tr3(
                "Próxima ação: revanche para manter o ritmo",
                "Next step: rematch to keep the momentum",
                "Siguiente paso: revancha para mantener el ritmo",
            ),
            _ => tr3(
                "Próxima ação: revanche, ou Treino para praticar golpes",
                "Next step: rematch, or Training to practice moves",
                "Siguiente paso: revancha, o Entrenamiento para practicar golpes",
            ),
        };
        line.to_string()
    }

    pub(super) fn results_progress(&mut self, winner: usize) {
        if self.replaying.is_some() || self.mode == Mode::Training {
            return;
        }
        let daily = self.daily_line();
        let achievement = self.achievement_line();
        let (line, goal) = match (daily, achievement) {
            (Some((dr, line, goal, fighter)), Some((ar, _))) if dr >= ar => {
                (line, Some((goal, fighter)))
            }
            (Some((_, line, goal, fighter)), None) => (line, Some((goal, fighter))),
            (_, Some((_, line))) => (line, None),
            (None, None) => (
                tr3(
                    "Desafios de hoje e conquistas em dia",
                    "Today's challenges and achievements are complete",
                    "Desafíos de hoy y logros al día",
                )
                .to_string(),
                None,
            ),
        };
        let action = self.next_action(winner, goal);
        let (x, y, w, h) = STRIP;
        self.ui.adapted_glass(x, y, w, h, hex("#7d5bff"), 0.92);
        for (i, text) in [line, action].iter().enumerate() {
            let shown = self.fit_line(text, 17.0, w - 32.0);
            let ink = if i == 0 { WHITE } else { hex("#ffcc33") };
            self.ui.text(
                &shown,
                x + 16.0,
                y + 19.0 + i as f32 * 19.0,
                17.0,
                ink,
                Align::Left,
                i == 0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::nearest;

    #[test]
    fn nearest_prefers_the_highest_ratio_then_the_smallest_gap() {
        assert_eq!(nearest(&[(1, 2, false), (2, 3, false)]), Some(1));
        assert_eq!(nearest(&[(1, 2, false), (2, 4, false)]), Some(0));
        assert_eq!(nearest(&[(2, 2, true), (0, 5, false)]), Some(1));
        assert_eq!(nearest(&[(2, 2, true)]), None);
        assert_eq!(nearest(&[]), None);
    }
}
