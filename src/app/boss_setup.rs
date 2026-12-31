use super::boss_pick::rules_line;
use super::boss_squad::{pick_choices, squad_cap, BOSS_SQUADS};
use super::*;
use crate::comic::{panel::Panel, INK};
use crate::i18n::tr3;
use ume_engine::matchs::{BOSS_ARENA_HALF_WIDTH, BOSS_STUN_TICKS};

const ROW_SQUAD: usize = 0;
const ROW_PICKS: usize = 1;
const ROW_BOSS: usize = 2;
pub(super) const ROW_GO: usize = 3;

impl App {
    pub(crate) fn boss_setup_screen(&mut self, mut row: usize) {
        row = row.min(ROW_GO);
        if !crate::boss_arena::preview(&self.ui) {
            crate::screen_art::ScreenArt::Select.background(&self.ui);
        }
        self.ui.motes(24, 0.8);
        let cap = squad_cap();
        let squad = self.boss.squad.clamp(1, cap);
        let daily = self.daily_boss();
        let daily_name = daily
            .map(|i| self.reg.chars[i].name.to_uppercase())
            .unwrap_or_else(|| "?".into());
        self.ui.adapted_header(
            tr3("MODO BOSS", "BOSS MODE", "MODO JEFE"),
            &format!("{squad}v1"),
            VW,
        );

        let squads: Vec<(usize, String)> = BOSS_SQUADS
            .iter()
            .filter(|&&n| n <= cap)
            .map(|&n| (n, n.to_string()))
            .collect();
        let picks = self.boss.picks();
        let choices: Vec<(usize, String)> = pick_choices(squad)
            .into_iter()
            .map(|n| {
                (
                    n,
                    if n == squad {
                        tr3("TODOS", "ALL", "TODOS").to_string()
                    } else {
                        n.to_string()
                    },
                )
            })
            .collect();
        let kinds = [
            (
                true,
                format!(
                    "{} · {}",
                    tr3("DO DIA", "DAILY", "DEL DÍA"),
                    self.fit_line(&daily_name, 24.0, 300.0)
                ),
            ),
            (false, tr3("ESCOLHER", "CHOOSE", "ELEGIR").to_string()),
        ];
        let mut changed = false;
        if let Some(n) = self.arena_row(
            ROW_SQUAD,
            row,
            tr3("SUA EQUIPE", "YOUR SQUAD", "TU EQUIPO"),
            &squads,
            squad,
        ) {
            self.boss.squad = n;
            row = ROW_SQUAD;
            changed = true;
        }
        if let Some(n) = self.arena_row(
            ROW_PICKS,
            row,
            tr3("VOCÊ ESCOLHE", "YOU PICK", "TÚ ELIGES"),
            &choices,
            picks,
        ) {
            self.boss.choose_picks(n);
            row = ROW_PICKS;
            changed = true;
        }
        if let Some(daily) = self.arena_row(
            ROW_BOSS,
            row,
            tr3("CHEFE", "BOSS", "JEFE"),
            &kinds,
            self.boss.daily,
        ) {
            self.boss.daily = daily;
            row = ROW_BOSS;
            changed = true;
        }
        let nav_dir = i32::from(self.c.pressed(nav::RIGHT)) - i32::from(self.c.pressed(nav::LEFT));
        if self.c.pressed(nav::DOWN) {
            row = (row + 1).min(ROW_GO);
            changed = true;
        }
        if self.c.pressed(nav::UP) {
            row = row.saturating_sub(1);
            changed = true;
        }
        if nav_dir != 0 {
            changed = true;
            match row {
                ROW_SQUAD => self.boss.squad = step_squad(&squads, squad, nav_dir),
                ROW_PICKS => self.boss.choose_picks(step_squad(&choices, picks, nav_dir)),
                ROW_BOSS => self.boss.daily = !self.boss.daily,
                _ => {}
            }
        }
        if changed {
            self.audio.sfx("select");
        }

        let info_y = 400.0;
        Panel::note(
            &self.ui,
            Rect::new(120.0, info_y, VW - 240.0, 180.0),
            hex("#e5213f"),
        );
        self.ui.text(
            &rules_line(),
            VW / 2.0,
            info_y + 44.0,
            24.0,
            hex("#b3122c"),
            Align::Center,
            true,
        );
        let wide = (BOSS_ARENA_HALF_WIDTH * 2.0) as u32;
        let stun = BOSS_STUN_TICKS / 60;
        let mut lines = vec![
            tr3(
                &format!("O chefe não cai, mas fica atordoado por {stun} segundos a cada barra de vida perdida."),
                &format!("The boss never falls, but it is stunned for {stun} seconds each time it loses a life bar."),
                &format!("El jefe no cae, pero queda aturdido {stun} segundos cada vez que pierde una barra de vida."),
            )
            .to_string(),
            squad_line(picks, squad - picks),
            tr3(
                &format!("Mapa: Santuário do Eclipse, {wide} px de largura. Novo chefe do dia em {}.", crate::tower::daily::countdown_label()),
                &format!("Map: Eclipse Sanctum, {wide} px wide. New daily boss in {}.", crate::tower::daily::countdown_label()),
                &format!("Mapa: Santuario del Eclipse, {wide} px de ancho. Nuevo jefe del día en {}.", crate::tower::daily::countdown_label()),
            )
            .to_string(),
        ];
        let record = self.daily_record_line(daily);
        lines.extend(record.clone());
        let gap = if record.is_some() { 24.0 } else { 32.0 };
        for (n, text) in lines.iter().enumerate() {
            let shown = self.fit_line(text, 18.0, VW - 280.0);
            let ink = if n == 3 { hex("#8a3f00") } else { INK };
            self.ui.text(
                &shown,
                144.0,
                info_y + 86.0 + n as f32 * gap,
                18.0,
                ink,
                Align::Left,
                false,
            );
        }

        let go = (VW / 2.0 - 170.0, 610.0, 340.0, 70.0);
        let hot = row == ROW_GO || self.hover_rect(go.0, go.1, go.2, go.3);
        self.ui.adapted_button(
            go.0,
            go.1,
            go.2,
            go.3,
            tr3("ESCOLHER LUTADORES", "PICK FIGHTERS", "ELEGIR LUCHADORES"),
            hot,
        );
        let start = self.clicked_rect(go.0, go.1, go.2, go.3)
            || (self.c.pressed(nav::OK | nav::START) && row == ROW_GO);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.audio.sfx("cancel");
            self.screen = Screen::Menu { cur: 15 };
            return;
        }
        if start {
            self.boss_begin_pick();
            return;
        }
        if self.c.pressed(nav::OK) && row != ROW_GO {
            row = (row + 1).min(ROW_GO);
        }
        self.screen = Screen::ArenaSetup { row };
    }

    fn daily_record_line(&self, daily: Option<usize>) -> Option<String> {
        let boss = &self.reg.chars.get(daily?)?.id;
        let best = self
            .player
            .boss_best
            .of(&crate::tower::utc_date_key(), boss)?;
        let (squad, time) = (best.squad, crate::player_card::clock(best.seconds));
        Some(
            tr3(
                &format!("Seu recorde de hoje contra este chefe: equipe de {squad}, {time}. Vença com menos lutadores ou mais rápido."),
                &format!("Your record against today's boss: squad of {squad}, {time}. Win with fewer fighters or faster."),
                &format!("Tu récord de hoy contra este jefe: equipo de {squad}, {time}. Gana con menos luchadores o más rápido."),
            )
            .to_string(),
        )
    }
}

fn squad_line(picks: usize, cpu: usize) -> String {
    if cpu == 0 {
        return tr3(
            "Você escolhe todos os lutadores da equipe. A CPU não completa nada.",
            "You pick every fighter of the squad. The CPU fills nothing.",
            "Eliges a todos los luchadores del equipo. La CPU no completa nada.",
        )
        .to_string();
    }
    tr3(
        &format!(
            "Escolhidos por você: {picks}. Sorteados pela CPU para completar a equipe: {cpu}."
        ),
        &format!("Picked by you: {picks}. Drawn by the CPU to fill the squad: {cpu}."),
        &format!("Elegidos por ti: {picks}. Sorteados por la CPU para completar el equipo: {cpu}."),
    )
    .to_string()
}

fn step_squad(values: &[(usize, String)], now: usize, dir: i32) -> usize {
    let at = values.iter().position(|v| v.0 == now).unwrap_or(0) as i32;
    values[(at + dir).clamp(0, values.len() as i32 - 1) as usize].0
}
