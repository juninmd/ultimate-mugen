use super::boss_pick::{rules_line, squad_cap, BOSS_PICKS, BOSS_SQUADS};
use super::*;
use crate::i18n::tr3;
use ume_engine::matchs::{ARENA_HALF_WIDTH, BOSS_MIN_TILES};

const ROW_SQUAD: usize = 0;
const ROW_BOSS: usize = 1;
const ROW_GO: usize = 2;

impl App {
    pub(crate) fn boss_setup_screen(&mut self, mut row: usize) {
        row = row.min(ROW_GO);
        crate::screen_art::ScreenArt::Select.background(&self.ui);
        self.ui.motes(24, 0.8);
        let cap = squad_cap();
        let squad = self.boss.squad.clamp(1, cap);
        let daily = self.daily_boss();
        let daily_name = daily.map(|i| self.reg.chars[i].name.to_uppercase()).unwrap_or_else(|| "?".into());
        self.ui.adapted_header(tr3("MODO BOSS", "BOSS MODE", "MODO JEFE"), &format!("{squad}v1"), VW);

        let squads: Vec<(usize, String)> = BOSS_SQUADS.iter().filter(|&&n| n <= cap).map(|&n| (n, n.to_string())).collect();
        let kinds = [
            (true, format!("{} · {}", tr3("DO DIA", "DAILY", "DEL DÍA"), self.fit_line(&daily_name, 24.0, 300.0))),
            (false, tr3("ESCOLHER", "CHOOSE", "ELEGIR").to_string()),
        ];
        let mut changed = false;
        if let Some(n) = self.arena_row(ROW_SQUAD, row, tr3("SUA EQUIPE", "YOUR SQUAD", "TU EQUIPO"), &squads, squad) {
            self.boss.squad = n;
            row = ROW_SQUAD;
            changed = true;
        }
        if let Some(daily) = self.arena_row(ROW_BOSS, row, tr3("CHEFE", "BOSS", "JEFE"), &kinds, self.boss.daily) {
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
                ROW_BOSS => self.boss.daily = !self.boss.daily,
                _ => {}
            }
        }
        if changed {
            self.audio.sfx("select");
        }

        let info_y = 400.0;
        crate::menu_art::glass(&self.ui, 120.0, info_y, VW - 240.0, 180.0, 1.0);
        self.ui.text(&rules_line(), VW / 2.0, info_y + 44.0, 24.0, hex("#ff6b7d"), Align::Center, true);
        let picks = squad.min(BOSS_PICKS);
        let random = squad - picks;
        let wide = (ARENA_HALF_WIDTH * 2.0) as u32 * BOSS_MIN_TILES;
        let lines = [
            tr3(
                "O chefe não sofre stun e não cai: só para quando a vida acaba.",
                "The boss never gets stunned or knocked down: it only stops when its life runs out.",
                "El jefe no sufre aturdimiento ni cae: solo se detiene cuando se acaba su vida.",
            )
            .to_string(),
            tr3(
                &format!("Você escolhe {picks} lutador(es); {random} aliado(s) da CPU completam a equipe."),
                &format!("You pick {picks} fighter(s); {random} CPU ally(ies) fill the squad."),
                &format!("Eliges {picks} luchador(es); {random} aliado(s) de la CPU completan el equipo."),
            )
            .to_string(),
            tr3(
                &format!("Arena do chefe: {wide} px de largura. Novo chefe do dia em {}.", crate::tower::daily::countdown_label()),
                &format!("Boss arena: {wide} px wide. New daily boss in {}.", crate::tower::daily::countdown_label()),
                &format!("Arena del jefe: {wide} px de ancho. Nuevo jefe del día en {}.", crate::tower::daily::countdown_label()),
            )
            .to_string(),
        ];
        for (n, text) in lines.iter().enumerate() {
            let shown = self.fit_line(text, 18.0, VW - 280.0);
            self.ui.text(&shown, 144.0, info_y + 86.0 + n as f32 * 32.0, 18.0, hex("#c9c2e2"), Align::Left, false);
        }

        let go = (VW / 2.0 - 170.0, 610.0, 340.0, 70.0);
        let hot = row == ROW_GO || self.hover_rect(go.0, go.1, go.2, go.3);
        self.ui.adapted_button(go.0, go.1, go.2, go.3, tr3("ESCOLHER LUTADORES", "PICK FIGHTERS", "ELEGIR LUCHADORES"), hot);
        let start = self.clicked_rect(go.0, go.1, go.2, go.3) || (self.c.pressed(nav::OK | nav::START) && row == ROW_GO);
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
}

fn step_squad(values: &[(usize, String)], now: usize, dir: i32) -> usize {
    let at = values.iter().position(|v| v.0 == now).unwrap_or(0) as i32;
    values[(at + dir).clamp(0, values.len() as i32 - 1) as usize].0
}
